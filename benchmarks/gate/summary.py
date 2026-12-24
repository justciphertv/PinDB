#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 Hive Foundry LLC
"""Release-gate scoreboard from a benchmarks/gate/run.sh output directory.

Usage: summary.py <run directory> [output.md]   (Markdown, to stdout without a second argument)

Every metric is reported as PinDB's advantage: how many times faster, higher or smaller PinDB is
than SQLite in the same round (SQLite time / PinDB time, PinDB rate / SQLite rate, SQLite bytes /
PinDB bytes). Above 1 means PinDB is ahead. A metric's advantage is the median of its paired
per-round values; the interval is a 95% bootstrap over rounds (rounds resampled, 10,000 draws,
fixed seed); "won" counts rounds where PinDB was ahead.

Status, following docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md:
  Passed      at least 2 rounds and the whole interval above 1
  Failed      the whole interval below 1 (with one round: the value below 1)
  Unresolved  otherwise
A gate row passes only when every workload under it passes. Every status is marked provisional
unless the run qualifies: SQLite 3.55.0 built from an amalgamation, at least 20% free space on
the work volume, a committed clean tree, at least 4 rounds and not a GATE_QUICK run. The reasons
are printed above the table. The competitive column is shown for reference; this script judges
the minimum only.
"""

import csv
import glob
import os
import random
import re
import statistics
import sys

TARGET_SQLITE = "3.55.0"


def read_env(run):
    env = {}
    # utf-8-sig: run.ps1 may write the file with a byte-order mark.
    with open(os.path.join(run, "env.txt"), encoding="utf-8-sig") as f:
        for line in f:
            key, _, value = line.rstrip("\n").partition("=")
            env[key] = value
    return env


def read_csv(path):
    """Data rows as dicts (skipping `#` lines) and the `#` header lines."""
    rows, notes, header = [], [], None
    with open(path, encoding="utf-8-sig") as f:
        for line in f:
            line = line.rstrip("\r\n")
            if not line:
                continue
            if line.startswith("#"):
                notes.append(line)
                continue
            fields = next(csv.reader([line]))
            if fields[0] in ("workload", "mode"):
                header = fields
                continue
            if header:
                rows.append(dict(zip(header, fields)))
    return rows, notes


def runs(run, engine, label):
    """{round: (rows, notes)} for the files <engine>-<label>-r<round>.csv."""
    found = {}
    for path in glob.glob(os.path.join(run, f"{engine}-{label}-r*.csv")):
        match = re.search(r"-r(\d+)\.csv$", path)
        if match:
            found[int(match.group(1))] = read_csv(path)
    return found


def value(rows, field, **match):
    for row in rows:
        if all(row.get(k) == str(v) for k, v in match.items()):
            return float(row[field])
    return None


def note(notes, pattern):
    for line in notes:
        found = re.search(pattern, line)
        if found:
            return found.group(1)
    return None


def sqlite_version(run):
    for path in sorted(glob.glob(os.path.join(run, "sqlite-conc-r*.csv"))):
        found = note(read_csv(path)[1], r"version=(\S+)")
        if found:
            return found
    return "unknown"


def bootstrap(values, draws=10_000):
    if len(values) < 2:
        return None
    rng = random.Random(20261222)
    medians = sorted(
        statistics.median(rng.choice(values) for _ in values) for _ in range(draws)
    )
    return medians[int(0.025 * draws)], medians[int(0.975 * draws) - 1]


class Metric:
    def __init__(self, row, name, minimum, competitive, unit, lower_is_better):
        self.row, self.name = row, name
        self.minimum, self.competitive = minimum, competitive
        self.unit, self.lower = unit, lower_is_better
        self.pindb, self.sqlite = {}, {}

    def add(self, round_, pindb, sqlite):
        if pindb is None or sqlite is None:
            return
        pindb, sqlite = float(pindb), float(sqlite)
        if pindb > 0 and sqlite > 0:
            self.pindb[round_], self.sqlite[round_] = pindb, sqlite

    def advantages(self):
        rounds = sorted(self.pindb)
        if self.lower:
            return [self.sqlite[r] / self.pindb[r] for r in rounds]
        return [self.pindb[r] / self.sqlite[r] for r in rounds]


def fmt(x, unit):
    if unit == "ns":
        return f"{x / 1000:.2f} µs" if x < 1e6 else f"{x / 1e6:.3f} ms"
    if unit == "/s":
        return f"{x:,.0f}/s"
    if unit == "KiB":
        return f"{x / 1024:.1f} MiB"
    if unit == "B":
        return f"{x / 1e6:.2f} MB" if x >= 1e6 else f"{x / 1e3:.1f} KB"
    return f"{x:g}"


def size_label(size):
    return f"{size // 1_000_000}M" if size >= 1_000_000 else f"{size // 1000}k"


def collect(run):
    metrics = []

    def metric(*args):
        metrics.append(Metric(*args))
        return metrics[-1]

    def paired(m, p_runs, s_runs, fetch_p, fetch_s):
        for r in p_runs.keys() & s_runs.keys():
            m.add(r, fetch_p(p_runs[r]), fetch_s(s_runs[r]))

    sizes = sorted(
        {
            int(found.group(1))
            for path in glob.glob(os.path.join(run, "pindb-idx-*-r*.csv"))
            for found in [re.search(r"idx-(\d+)-r", path)]
            if found
        }
    )
    reads = [
        ("Prepared point reads", "pk_point", "2–3×"),
        ("Covering index scans", "prefix_eq16", "2×"),
        ("Covering index scans", "composite_eq_range", "2×"),
        ("Covering index scans", "range32", "2×"),
        ("Covering index scans", "range1024", "2×"),
        ("Non-covering index lookups", "unique_point", "1.5–2×"),
    ]
    writes = [
        ("Plain batch inserts", "insert_plain", "2×"),
        ("Indexed batch inserts", "insert_indexed", "2×"),
        ("Single-writer durable transactions", "update_indexed", "1.5×"),
    ]
    for size in sizes:
        p_runs, s_runs = runs(run, "pindb", f"idx-{size}"), runs(run, "sqlite", f"idx-{size}")
        label = size_label(size)
        for gate, workload, competitive in reads + writes:
            m = metric(gate, f"{workload}, {label}", "Faster", competitive, "ns", True)
            paired(
                m, p_runs, s_runs,
                lambda d, w=workload: value(d[0], "ns_per_op", workload=w, path="pindb_prepared"),
                lambda d, w=workload: value(d[0], "ns_per_op", workload=w, path="sqlite_prepared"),
            )
        m = metric("Database footprint", f"file bytes, {label}", "Smaller", "10–20% smaller", "B", True)
        paired(
            m, p_runs, s_runs,
            lambda d: note(d[1], r"footprint_bytes=(\d+)"),
            lambda d: note(d[1], r"footprint_bytes=(\d+)"),
        )
        for workload in ("insert_indexed", "insert_plain"):
            m = metric(
                "Write amplification", f"WAL bytes per commit, {workload}, {label}",
                "Lower", "30–50% lower", "B", True,
            )
            pattern = rf"wal_bytes_per_commit {workload}=([\d.]+)"
            paired(m, p_runs, s_runs, lambda d, p=pattern: note(d[1], p), lambda d, p=pattern: note(d[1], p))

    p_sql, s_sql = runs(run, "pindb", "sql"), runs(run, "sqlite", "sql")
    for gate, workload, p_path, s_path, competitive in [
        ("Unprepared SQL reads", "point_read", "sql_unprepared", "sqlite_unprepared", "1.5–2×"),
        ("Range scans", "range_read", "sql_prepared", "sqlite_prepared", "2×"),
        ("Range scans", "range_read", "sql_visit_ref", "sqlite_prepared", "2×"),
    ]:
        m = metric(gate, f"{workload} ({p_path}), 100k", "Faster", competitive, "ns", True)
        paired(
            m, p_sql, s_sql,
            lambda d, w=workload, p=p_path: value(d[0], "ns_per_op", workload=w, path=p),
            lambda d, w=workload, p=s_path: value(d[0], "ns_per_op", workload=w, path=p),
        )

    p_conc, s_conc = runs(run, "pindb", "conc"), runs(run, "sqlite", "conc")
    threads = sorted(
        {int(row["threads"]) for rows, _ in p_conc.values() for row in rows if row["mode"] == "writers"}
    )
    for gate, mode, competitive in [
        ("Concurrent durable transactions", "writers", "5–10×"),
        ("Concurrent readers", "readers", "2–4×"),
        ("Mixed workloads", "mixed_reads", "2–3×"),
        ("Mixed workloads", "mixed_writes", "2–3×"),
    ]:
        for n in threads:
            if n == 1:
                continue
            m = metric(gate, f"{mode}, {n} threads", "Faster", competitive, "/s", False)
            paired(
                m, p_conc, s_conc,
                lambda d, md=mode, t=n: value(d[0], "per_s", mode=md, threads=t),
                lambda d, md=mode, t=n: value(d[0], "per_s", mode=md, threads=t),
            )
    for workload, label in [
        ("startup_open", "clean open, 100k"),
        ("startup_first_read", "first read after open, 100k"),
        ("startup_to_first_row", "open to first row, 100k"),
    ]:
        m = metric("Startup", label, "Faster", "2×", "ns", True)
        paired(
            m, p_conc, s_conc,
            lambda d, w=workload: value(d[0], "p50_ns", mode=w),
            lambda d, w=workload: value(d[0], "p50_ns", mode=w),
        )

    def peak(data):
        values = [float(row["peak_rss_kib"]) for row in data[0] if row.get("peak_rss_kib")]
        return max(values) if values else None

    def process_peak(data):
        return note(data[1], r"process_peak_rss_kib=(\d+)")

    # Linux: the highest per-cell VmHWM. Windows (run.ps1): the whole process's peak working
    # set, fixture load included, sampled by the runner for both engines alike.
    cells = all(peak(d) is not None for d in list(p_conc.values()) + list(s_conc.values()))
    if cells or not p_conc:
        m = metric(
            "Memory consumption", "peak RSS over the concurrency cells, 16 MiB cache",
            "Lower", "20–30% lower", "KiB", True,
        )
        paired(m, p_conc, s_conc, peak, peak)
    else:
        m = metric(
            "Memory consumption", "process peak working set, concbench, 16 MiB cache",
            "Lower", "20–30% lower", "KiB", True,
        )
        paired(m, p_conc, s_conc, process_peak, process_peak)
    return metrics


def status(advantages):
    if not advantages:
        return "Not measured", None
    interval = bootstrap(advantages)
    if interval is None:
        return ("Failed" if advantages[0] < 1 else "Unresolved"), None
    low, high = interval
    if low > 1:
        return "Passed", interval
    if high < 1:
        return "Failed", interval
    return "Unresolved", interval


def qualification(env, version):
    reasons = []
    if version != TARGET_SQLITE:
        reasons.append(f"SQLite is {version}, not the target {TARGET_SQLITE}")
    if env.get("sqlite_source", "system") == "system":
        reasons.append("SQLite came from the system library, not an amalgamation")
    free = env.get("work_free_pct", "")
    if not free.isdigit() or int(free) < 20:
        reasons.append(f"the work volume has {free or 'unknown'}% free, below 20%")
    if env.get("quick") == "1":
        reasons.append("GATE_QUICK run: operation counts are too small for any result")
    rounds = int(env.get("rounds", "0") or 0)
    if rounds < 4:
        reasons.append(f"{rounds} rounds, below 4")
    if env.get("commit", "").endswith("-dirty"):
        reasons.append("built from a working tree with uncommitted changes")
    return reasons


def main():
    run = sys.argv[1] if len(sys.argv) > 1 else "."
    if len(sys.argv) > 2:
        sys.stdout = open(sys.argv[2], "w", encoding="utf-8", newline="\n")
    env = read_env(run)
    version = sqlite_version(run)
    reasons = qualification(env, version)

    print("# Release-gate scoreboard\n")
    print(
        f"Commit `{env.get('commit')}`, {env.get('date_utc')}. {env.get('cpu')}, "
        f"{env.get('cpus_online')} CPUs, {env.get('work_fs')} with {env.get('work_free_pct')}% free, "
        f"device {env.get('device')}, write cache {env.get('write_cache')}, {env.get('uname')}. "
        f"SQLite {version} ({env.get('sqlite_source')}). PinDB formats `{env.get('pindb_formats')}`. "
        f"{env.get('rounds')} rounds, fixture sizes {env.get('idx_rows')}, threads {env.get('threads')}.\n"
    )
    if reasons:
        print("**Provisional run.** Every status below is provisional because:\n")
        for reason in reasons:
            print(f"- {reason}")
        print()
    print(
        "PinDB advantage: how many times faster, higher or smaller PinDB is than SQLite (above 1 "
        "means PinDB is ahead). Median of paired rounds, 95% bootstrap interval, rounds won.\n"
    )
    print("| Gate row | Workload | Minimum | Competitive | PinDB | SQLite | PinDB advantage | Won | Status |")
    print("|---|---|---|---|---:|---:|---|---|---|")
    verdicts = {}
    for m in collect(run):
        adv = m.advantages()
        state, interval = status(adv)
        verdicts.setdefault(m.row, []).append(state)
        shown = state + (" (provisional)" if reasons and state != "Not measured" else "")
        if not adv:
            print(f"| {m.row} | {m.name} | {m.minimum} | {m.competitive} | – | – | – | – | {shown} |")
            continue
        ci = f" [{interval[0]:.2f}, {interval[1]:.2f}]" if interval else ""
        print(
            f"| {m.row} | {m.name} | {m.minimum} | {m.competitive} | "
            f"{fmt(statistics.median(m.pindb.values()), m.unit)} | "
            f"{fmt(statistics.median(m.sqlite.values()), m.unit)} | "
            f"{statistics.median(adv):.2f}×{ci} | {sum(a > 1 for a in adv)}/{len(adv)} | {shown} |"
        )
    print("\n## Gate rows\n")
    for row, states in verdicts.items():
        if all(s == "Not measured" for s in states):
            verdict = "Not measured"
        elif all(s == "Passed" for s in states):
            verdict = "Passed"
        elif any(s == "Failed" for s in states):
            verdict = "Failed"
        else:
            verdict = "Unresolved"
        if reasons and verdict != "Not measured":
            verdict += " (provisional)"
        print(f"- **{row}:** {verdict}")


if __name__ == "__main__":
    main()
