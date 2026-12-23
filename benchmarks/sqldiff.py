#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright © 2026 Hive Foundry LLC
"""Runs a PinSQL differential script through SQLite and diffs the per-statement results.

Stdlib only. Run with `python -I` so no local module can shadow `sqlite3`.

    python -I benchmarks/sqldiff.py --script OUT/seed-1.sql --pinsql OUT/seed-1.pinsql.txt

The script is one statement per line, without a trailing semicolon. It is run as-is through
Python's `sqlite3` in autocommit mode, with three adjustments that only touch the SQLite side and
are listed in docs/SQL_DIALECT.md ("SQLite differential scope"):

* `BIGINT` becomes `INTEGER` in CREATE TABLE, because STRICT tables do not accept `BIGINT`.
* CREATE TABLE gets a `STRICT` suffix.
* Every SELECT without its own ORDER BY gets `ORDER BY <primary key>` before its LIMIT, because
  PinSQL returns rows in primary-key order and SQLite does not guarantee that order without
  ORDER BY. A SELECT that has one (the `query` profile) runs unchanged.

Result lines use the same format as `crates/pinsql/examples/sqldiff.rs`. Errors compare by class
only: `constraint`, `no_table` or `other`. Exit status is 0 when every line matches, 1 on any
mismatch, and 2 on a usage or input error.
"""

import argparse
import collections
import re
import sqlite3
import sys


def render(value):
    if value is None:
        return "NULL"
    if isinstance(value, int):
        return str(value)
    if isinstance(value, float):
        # AVG is the only float the workload produces; sqldiff.rs prints six decimals too.
        return f"{value:.6f}"
    return value


def error_class(error):
    if isinstance(error, sqlite3.IntegrityError):
        return "constraint"
    if isinstance(error, sqlite3.OperationalError) and "no such table" in str(error):
        return "no_table"
    return "other"


def sqlite_results(lines):
    """Runs every statement and returns (result lines, kind counts)."""
    conn = sqlite3.connect(":memory:", isolation_level=None)
    primary_keys = {}
    out = []
    kinds = collections.Counter()
    for number, sql in enumerate(lines, 1):
        word = sql.split(None, 1)[0].upper()
        try:
            if sql.startswith("CREATE INDEX"):
                conn.execute(sql)
                out.append(f"{number}\tddl")
                kinds["ddl"] += 1
            elif word == "CREATE":
                match = re.match(r"CREATE TABLE IF NOT EXISTS (\w+) \(", sql)
                table = match.group(1)
                keys = re.search(r"PRIMARY KEY \(([^)]*)\)", sql).group(1)
                primary_keys[table] = [key.strip() for key in keys.split(",")]
                conn.execute(sql.replace("BIGINT", "INTEGER") + " STRICT")
                out.append(f"{number}\tddl")
                kinds["ddl"] += 1
            elif word == "DROP":
                conn.execute(sql)
                out.append(f"{number}\tddl")
                kinds["ddl"] += 1
            elif word == "SELECT":
                table = re.search(r"FROM (\w+)", sql).group(1)
                order = ""
                if table in primary_keys and " ORDER BY " not in sql:
                    order = " ORDER BY " + ", ".join(primary_keys[table])
                index = sql.find(" LIMIT ")
                if index >= 0:
                    executed = sql[:index] + order + sql[index:]
                else:
                    executed = sql + order
                rows = conn.execute(executed).fetchall()
                fields = [",".join(render(value) for value in row) for row in rows]
                out.append("\t".join([str(number), "select", str(len(rows))] + fields))
                kinds["select"] += 1
            elif word in ("INSERT", "UPDATE", "DELETE"):
                cursor = conn.execute(sql)
                out.append(f"{number}\tcount\t{cursor.rowcount}")
                kinds[word.lower()] += 1
            elif word in ("BEGIN", "COMMIT", "ROLLBACK"):
                conn.execute(sql)
                out.append(f"{number}\ttx")
                kinds["tx"] += 1
            else:
                raise ValueError(f"line {number}: unsupported statement {word}")
        except sqlite3.Error as error:
            cls = error_class(error)
            out.append(f"{number}\terror\t{cls}")
            kinds["error:" + cls] += 1
    conn.close()
    return out, kinds


def unordered(line):
    """A select result line with its row fields sorted; other lines unchanged."""
    fields = line.split("\t")
    if len(fields) >= 3 and fields[1] == "select":
        return "\t".join(fields[:3] + sorted(fields[3:]))
    return line


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--script", required=True, help="SQL script, one statement per line")
    parser.add_argument("--pinsql", required=True, help="PinSQL result lines for the script")
    parser.add_argument("--sqlite-out", help="write SQLite's result lines here")
    parser.add_argument("--show", type=int, default=10, help="differences to print")
    parser.add_argument(
        "--unordered",
        action="store_true",
        help="compare SELECT rows as a multiset (for scripts whose queries use index order)",
    )
    args = parser.parse_args()

    try:
        with open(args.script, encoding="utf-8") as handle:
            lines = handle.read().split("\n")
        with open(args.pinsql, encoding="utf-8") as handle:
            pinsql = handle.read().splitlines()
    except OSError as error:
        print(f"sqldiff: {error}", file=sys.stderr)
        return 2
    if lines and lines[-1] == "":
        lines.pop()

    sqlite_lines, kinds = sqlite_results(lines)
    if args.sqlite_out:
        with open(args.sqlite_out, "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(sqlite_lines) + "\n")

    differences = []
    if len(pinsql) != len(lines):
        print(
            f"sqldiff: PinSQL wrote {len(pinsql)} result lines for {len(lines)} statements",
            file=sys.stderr,
        )
        return 1
    for index, (ours, theirs) in enumerate(zip(pinsql, sqlite_lines)):
        if args.unordered:
            ours, theirs = unordered(ours), unordered(theirs)
        if ours != theirs:
            differences.append((index + 1, lines[index], ours, theirs))

    print(f"statements={len(lines)} mismatches={len(differences)}")
    print("sqlite kinds: " + ", ".join(f"{k}={v}" for k, v in sorted(kinds.items())))
    for number, sql, ours, theirs in differences[: args.show]:
        print(f"line {number}: {sql}")
        print(f"  pinsql: {ours}")
        print(f"  sqlite: {theirs}")
    return 1 if differences else 0


if __name__ == "__main__":
    sys.exit(main())
