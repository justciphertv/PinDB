// SPDX-License-Identifier: MPL-2.0
// Copyright 2026 Hive Foundry LLC

// SQLite counterpart of crates/pinsql/examples/joinbench.rs.
//
// Same fixture (customers, orders and the index on orders(cid), same deterministic rows), same
// PRNG and seeds, same statements, operation counts and CSV columns, and the same checksum: the
// sum of every integer column of every row, so its rows can be compared with joinbench output.
// Statements are prepared once, then bound, stepped and reset per operation. The database uses
// journal_mode=WAL, page_size=8192 and a 64 MiB cache.
//
// Linux: gcc -O2 -std=c17 -Wall -Wextra -Werror benchmarks/sqlite-joinbench.c -lsqlite3 -o sqlite-joinbench
// Build (MinGW-w64, Windows SDK SQLite):
//   gcc -O2 -std=c17 -Wall -Wextra -Werror -I"%WindowsSdkInclude%\um" benchmarks/sqlite-joinbench.c
//       "%WindowsSdkLib%\um\x64\winsqlite3.lib" -o sqlite-joinbench.exe
// Run: set PINBENCH_WORK_DIR to a directory on the measured volume, then
//   sqlite-joinbench [--customers N] [--orders N] [--trials N] [--ops N] [--scan-ops N]
// stdout: `#` header lines and the median CSV. stderr: per-trial rows.

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#define PATH_SEP "\\"
#else
#define _POSIX_C_SOURCE 200809L
#include <time.h>
#include <unistd.h>
#define PATH_SEP "/"
#define MAX_PATH 4096
#endif
#if defined(PINBENCH_SQLITE_AMALGAMATION) || !defined(_WIN32)
#include "sqlite3.h"
#else
#include <winsqlite/winsqlite3.h>
#endif
#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    int64_t customers, orders;
    unsigned trials, ops, scan_ops;
} Config;

#ifdef _WIN32
static LONGLONG frequency;
#endif

static void die(const char *message, const char *detail) {
    fprintf(stderr, "error: %s%s%s\n", message, detail ? ": " : "", detail ? detail : "");
    exit(1);
}

static void expect(sqlite3 *db, int actual, int wanted, const char *operation) {
    if (actual != wanted) {
        fprintf(stderr, "%s: got %d, expected %d (%s)\n", operation, actual, wanted,
                db ? sqlite3_errmsg(db) : "database unavailable");
        exit(1);
    }
}

static void execute(sqlite3 *db, const char *sql) {
    expect(db, sqlite3_exec(db, sql, NULL, NULL, NULL), SQLITE_OK, sql);
}

static sqlite3_stmt *prepare(sqlite3 *db, const char *sql) {
    sqlite3_stmt *stmt = NULL;
    expect(db, sqlite3_prepare_v2(db, sql, -1, &stmt, NULL), SQLITE_OK, sql);
    return stmt;
}

// The joinbench PRNG (xorshift64).
static int64_t below(uint64_t *state, int64_t bound) {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    return (int64_t)(*state % (uint64_t)bound);
}

static uint64_t now_ns(void) {
#ifdef _WIN32
    LARGE_INTEGER counter;
    QueryPerformanceCounter(&counter);
    return (uint64_t)((double)counter.QuadPart * 1e9 / (double)frequency);
#else
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) die("clock_gettime", NULL);
    return (uint64_t)t.tv_sec * UINT64_C(1000000000) + (uint64_t)t.tv_nsec;
#endif
}

static unsigned parse_unsigned(const char *text) {
    char *end = NULL;
    unsigned long value = strtoul(text, &end, 10);
    if (!text[0] || *end || value == 0 || value > 1000000000ul) die("bad number", text);
    return (unsigned)value;
}

static Config parse_args(int argc, char **argv) {
    Config config = {10000, 200000, 5, 200, 10};
    for (int i = 1; i < argc; i += 2) {
        if (i + 1 >= argc) die("missing value for", argv[i]);
        if (!strcmp(argv[i], "--customers")) config.customers = parse_unsigned(argv[i + 1]);
        else if (!strcmp(argv[i], "--orders")) config.orders = parse_unsigned(argv[i + 1]);
        else if (!strcmp(argv[i], "--trials")) config.trials = parse_unsigned(argv[i + 1]);
        else if (!strcmp(argv[i], "--ops")) config.ops = parse_unsigned(argv[i + 1]);
        else if (!strcmp(argv[i], "--scan-ops")) config.scan_ops = parse_unsigned(argv[i + 1]);
        else die("unknown flag", argv[i]);
    }
    if (config.customers < 1000 || config.orders < 2000)
        die("--customers must be at least 1000 and --orders at least 2000", NULL);
    if (config.trials > 64) die("--trials must be at most 64", NULL);
    return config;
}

static void build(sqlite3 *db, const Config *config) {
    execute(db, "CREATE TABLE customers(id INTEGER PRIMARY KEY, name TEXT NOT NULL)");
    execute(db, "CREATE TABLE orders(id INTEGER PRIMARY KEY, cid INTEGER NOT NULL,"
                " amount INTEGER NOT NULL)");
    execute(db, "CREATE INDEX orders_cid ON orders(cid)");
    const int64_t owners = config->customers * 9 / 10;
    sqlite3_stmt *insert = prepare(db, "INSERT INTO customers VALUES(?1, ?2)");
    execute(db, "BEGIN");
    for (int64_t id = 0; id < config->customers; id++) {
        char name[32];
        (void)snprintf(name, sizeof name, "customer-%05" PRId64, id);
        sqlite3_bind_int64(insert, 1, id);
        sqlite3_bind_text(insert, 2, name, -1, SQLITE_TRANSIENT);
        expect(db, sqlite3_step(insert), SQLITE_DONE, "insert customer");
        expect(db, sqlite3_reset(insert), SQLITE_OK, "reset");
    }
    execute(db, "COMMIT");
    sqlite3_finalize(insert);
    insert = prepare(db, "INSERT INTO orders VALUES(?1, ?2, ?3)");
    execute(db, "BEGIN");
    for (int64_t id = 0; id < config->orders; id++) {
        sqlite3_bind_int64(insert, 1, id);
        sqlite3_bind_int64(insert, 2, (id * 7919) % owners);
        sqlite3_bind_int64(insert, 3, (id * 31) % 100003);
        expect(db, sqlite3_step(insert), SQLITE_DONE, "insert order");
        expect(db, sqlite3_reset(insert), SQLITE_OK, "reset");
    }
    execute(db, "COMMIT");
    sqlite3_finalize(insert);
    execute(db, "ANALYZE");
    execute(db, "PRAGMA wal_checkpoint(TRUNCATE)");
}

typedef struct {
    uint64_t rows;
    int64_t checksum;
} Acc;

// Steps a bound statement to the end, folding its rows into `acc`, and resets it.
static void visit(sqlite3 *db, sqlite3_stmt *stmt, Acc *acc) {
    int rc;
    const int columns = sqlite3_column_count(stmt);
    while ((rc = sqlite3_step(stmt)) == SQLITE_ROW) {
        acc->rows++;
        for (int i = 0; i < columns; i++)
            if (sqlite3_column_type(stmt, i) == SQLITE_INTEGER)
                acc->checksum += sqlite3_column_int64(stmt, i);
    }
    expect(db, rc, SQLITE_DONE, "step");
    expect(db, sqlite3_reset(stmt), SQLITE_OK, "reset");
}

static void range(sqlite3_stmt *stmt, int64_t low, int64_t high) {
    sqlite3_bind_int64(stmt, 1, low);
    sqlite3_bind_int64(stmt, 2, high);
}

static int compare(const void *a, const void *b) {
    const double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

int main(int argc, char **argv) {
#ifdef _WIN32
    LARGE_INTEGER f;
    QueryPerformanceFrequency(&f);
    frequency = f.QuadPart;
#endif
    const Config config = parse_args(argc, argv);
    const char *base = getenv("PINBENCH_WORK_DIR");
    if (!base || !base[0]) die("PINBENCH_WORK_DIR is not set; point it at the benchmark volume", NULL);
    char path[MAX_PATH], wal[MAX_PATH + 8], shm[MAX_PATH + 8];
    (void)snprintf(path, sizeof path, "%s" PATH_SEP "sqlite-joinbench-%lld.db", base,
                   (long long)now_ns());
    (void)snprintf(wal, sizeof wal, "%s-wal", path);
    (void)snprintf(shm, sizeof shm, "%s-shm", path);
    sqlite3 *db = NULL;
    expect(db, sqlite3_open_v2(path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, NULL),
           SQLITE_OK, "open");
    execute(db, "PRAGMA page_size=8192");
    execute(db, "PRAGMA journal_mode=WAL");
    execute(db, "PRAGMA cache_size=-65536");
    build(db, &config);

    sqlite3_stmt *pk_join = prepare(db,
        "SELECT o.id, o.amount, c.id FROM orders o JOIN customers c ON c.id = o.cid"
        " WHERE o.id >= ?1 AND o.id < ?2");
    sqlite3_stmt *order_range =
        prepare(db, "SELECT id, amount, cid FROM orders WHERE id >= ?1 AND id < ?2");
    sqlite3_stmt *customer = prepare(db, "SELECT id FROM customers WHERE id = ?1");
    sqlite3_stmt *left_join = prepare(db,
        "SELECT c.id, o.id, o.amount FROM customers c LEFT JOIN orders o ON o.cid = c.id"
        " WHERE c.id >= ?1 AND c.id < ?2");
    sqlite3_stmt *group_join = prepare(db,
        "SELECT c.name, COUNT(*), SUM(o.amount) FROM customers c JOIN orders o ON o.cid = c.id"
        " WHERE c.id >= ?1 AND c.id < ?2 GROUP BY c.name");
    sqlite3_stmt *group_scan =
        prepare(db, "SELECT cid, COUNT(*), SUM(amount) FROM orders GROUP BY cid");
    sqlite3_stmt *top_k = prepare(db, "SELECT id, amount FROM orders ORDER BY amount DESC LIMIT 10");
    sqlite3_stmt *full_scan = prepare(db, "SELECT id, amount FROM orders WHERE amount < 0");

    printf("# sqlite-joinbench sqlite=%s customers=%" PRId64 " orders=%" PRId64
           " trials=%u ops=%u scan_ops=%u\n",
           sqlite3_libversion(), config.customers, config.orders, config.trials, config.ops,
           config.scan_ops);
    printf("workload,ops,rows_per_op,checksum,us_per_op\n");
    fprintf(stderr, "workload,trial,us_per_op\n");
    static const char *workloads[] = {"pk_join",    "pk_lookups", "left_join",
                                      "group_join", "group_scan", "top_k", "full_scan"};
    int64_t *cids = malloc(1000 * sizeof *cids);
    if (!cids) die("out of memory", NULL);
    for (unsigned w = 0; w < 7; w++) {
        const char *workload = workloads[w];
        const int scan = !strcmp(workload, "group_scan") || !strcmp(workload, "top_k") ||
                         !strcmp(workload, "full_scan");
        const unsigned ops = scan ? config.scan_ops : config.ops;
        double times[64];
        Acc result = {0, 0};
        for (unsigned trial = 0; trial < config.trials; trial++) {
            // `pk_lookups` reads the same orders as `pk_join`.
            const uint64_t seed = !strcmp(workload, "pk_lookups") ? 0 : w;
            uint64_t state = UINT64_C(0x9e3779b97f4a7c15) ^ (seed + 1);
            Acc acc = {0, 0};
            const uint64_t began = now_ns();
            for (unsigned op = 0; op < ops; op++) {
                if (!strcmp(workload, "pk_join")) {
                    const int64_t low = below(&state, config.orders - 1000);
                    range(pk_join, low, low + 1000);
                    visit(db, pk_join, &acc);
                } else if (!strcmp(workload, "pk_lookups")) {
                    const int64_t low = below(&state, config.orders - 1000);
                    range(order_range, low, low + 1000);
                    int count = 0, rc;
                    while ((rc = sqlite3_step(order_range)) == SQLITE_ROW) {
                        acc.checksum += sqlite3_column_int64(order_range, 0) +
                                        sqlite3_column_int64(order_range, 1);
                        cids[count++] = sqlite3_column_int64(order_range, 2);
                    }
                    expect(db, rc, SQLITE_DONE, "step range");
                    expect(db, sqlite3_reset(order_range), SQLITE_OK, "reset range");
                    for (int i = 0; i < count; i++) {
                        sqlite3_bind_int64(customer, 1, cids[i]);
                        visit(db, customer, &acc);
                    }
                } else if (!strcmp(workload, "left_join") || !strcmp(workload, "group_join")) {
                    sqlite3_stmt *stmt = !strcmp(workload, "left_join") ? left_join : group_join;
                    const int64_t low = below(&state, config.customers - 100);
                    range(stmt, low, low + 100);
                    visit(db, stmt, &acc);
                } else {
                    sqlite3_stmt *stmt = !strcmp(workload, "group_scan") ? group_scan
                                         : !strcmp(workload, "top_k")    ? top_k
                                                                         : full_scan;
                    visit(db, stmt, &acc);
                }
            }
            times[trial] = (double)(now_ns() - began) / 1e3 / ops;
            fprintf(stderr, "%s,%u,%.2f\n", workload, trial, times[trial]);
            result = acc;
        }
        qsort(times, config.trials, sizeof times[0], compare);
        printf("%s,%u,%" PRIu64 ",%" PRId64 ",%.2f\n", workload, ops, result.rows / ops,
               result.checksum, times[config.trials / 2]);
    }
    free(cids);
    sqlite3_stmt *all[] = {pk_join,    order_range, customer, left_join,
                           group_join, group_scan,  top_k,    full_scan};
    for (unsigned i = 0; i < sizeof all / sizeof all[0]; i++) sqlite3_finalize(all[i]);
    expect(db, sqlite3_close(db), SQLITE_OK, "close");
    remove(path);
    remove(wal);
    remove(shm);
    return 0;
}
