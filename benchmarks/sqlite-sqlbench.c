// SPDX-License-Identifier: MPL-2.0
// Copyright 2026 Hive Foundry LLC

// SQLite counterpart of crates/pinsql/examples/sqlbench.rs.
//
// Same fixture (`accounts(id, name, balance)`, same deterministic rows), same PRNG and seeds, same
// operation counts, same per-operation checks and the same CSV columns, so its rows can be joined
// with sqlbench output on (workload, rows, ops). Paths:
// * `sqlite_unprepared`: SQL text built, prepared, stepped and finalized per operation.
// * `sqlite_prepared`: statements prepared once, then bound, stepped and reset per operation.
// Both run in autocommit mode with journal_mode=WAL and synchronous=FULL, so each UPDATE commits
// durably. Each path gets a freshly built fixture.
//
// Linux: gcc -O2 -std=c17 -Wall -Wextra -Werror benchmarks/sqlite-sqlbench.c -lsqlite3 -o sqlite-sqlbench
// Build (MinGW-w64, Windows SDK SQLite):
//   gcc -O2 -std=c17 -Wall -Wextra -Werror -I"%WindowsSdkInclude%\um" benchmarks/sqlite-sqlbench.c
//       "%WindowsSdkLib%\um\x64\winsqlite3.lib" -o sqlite-sqlbench.exe
// Run: set PINBENCH_WORK_DIR to a directory on the measured volume, then
//   sqlite-sqlbench.exe [--rows N] [--trials N] [--ops N] [--update-ops N] [--cache-mib N]
//                       [--device-label TEXT]
// stdout: `#` header lines and the median CSV. stderr: per-trial rows. See docs/SQL_BENCHMARKS.md.

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#define PATH_SEP "\\"
#else
#define _POSIX_C_SOURCE 200809L
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#define PATH_SEP "/"
#define MAX_PATH 4096
#endif
/* Build against the Windows SDK's winsqlite3 by default, or against a SQLite amalgamation with
 * -DPINBENCH_SQLITE_AMALGAMATION -I<amalgamation dir> and sqlite3.c on the command line.
 * Linux and other POSIX systems always use sqlite3.h (system library or amalgamation). */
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

enum { READ_SPAN = 32, NAME_BYTES = 32, SQL_BYTES = 160 };

typedef struct {
    uint64_t rows;
    unsigned trials, read_ops, update_ops, cache_mib;
    const char *device_label;
} Config;

typedef struct {
    double mean_ns;
    uint64_t p50_ns, p99_ns;
} Trial;

typedef struct {
    const char *workload, *path;
    unsigned ops;
    Trial trials[64];
    unsigned count;
} Result;

static Result results[8];
static unsigned result_count;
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

static void check_setting(sqlite3 *db, const char *pragma, const char *wanted) {
    sqlite3_stmt *stmt = prepare(db, pragma);
    expect(db, sqlite3_step(stmt), SQLITE_ROW, pragma);
    const char *got = (const char *)sqlite3_column_text(stmt, 0);
    if (!got || strcmp(got, wanted) != 0) {
        fprintf(stderr, "%s: wanted %s, got %s\n", pragma, wanted, got ? got : "(null)");
        exit(1);
    }
    expect(db, sqlite3_finalize(stmt), SQLITE_OK, "finalize setting");
}

// The sqlbench PRNG (xorshift64*), seeded with `seed | 1`.
static uint64_t rng_next(uint64_t *state) {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    return *state * UINT64_C(0x2545F4914F6CDD1D);
}

static void draw(uint64_t seed, uint64_t bound, unsigned count, uint64_t *out) {
    uint64_t state = seed | 1;
    for (unsigned i = 0; i < count; i++) out[i] = rng_next(&state) % bound;
}

static void name_of(uint64_t id, char name[NAME_BYTES]) {
    (void)snprintf(name, NAME_BYTES, "acct-%08" PRIu64, id);
}

static int64_t balance_of(uint64_t id) { return (int64_t)((id * 37) % 100003); }

static int64_t update_balance(unsigned trial, unsigned index) {
    return (int64_t)((uint64_t)trial * 1000000000u + index + 1);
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

// Whether `got` (length `len`) equals name_of(id). Formats digits by hand, as sqlbench does, so
// both harnesses spend the same work on the check inside the timed loop.
static int name_matches(uint64_t id, const unsigned char *got, int len) {
    static const char prefix[] = "acct-";
    if (!got || len != 13 || memcmp(got, prefix, 5) != 0) return 0;
    for (int i = 12; i >= 5; i--) {
        if (got[i] != (unsigned char)('0' + id % 10)) return 0;
        id /= 10;
    }
    return id == 0;
}

// Checks the current row of `stmt` against the fixture row (id, name, balance).
static void check_row(sqlite3_stmt *stmt, uint64_t id, int64_t balance) {
    const unsigned char *got = sqlite3_column_text(stmt, 1);
    const int len = sqlite3_column_bytes(stmt, 1);
    if (sqlite3_column_count(stmt) != 3 || sqlite3_column_int64(stmt, 0) != (int64_t)id ||
        !name_matches(id, got, len) || sqlite3_column_int64(stmt, 2) != balance) {
        fprintf(stderr, "row mismatch for id %" PRIu64 "\n", id);
        exit(1);
    }
}

static sqlite3 *open_fixture(const char *path, const Config *config) {
    sqlite3 *db = NULL;
    expect(db, sqlite3_open_v2(path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, NULL),
           SQLITE_OK, "open");
    execute(db, "PRAGMA page_size=8192");
    check_setting(db, "PRAGMA journal_mode=WAL", "wal");
    execute(db, "PRAGMA synchronous=FULL");
    check_setting(db, "PRAGMA synchronous", "2");
    char sql[SQL_BYTES], wanted[32];
    (void)snprintf(sql, sizeof sql, "PRAGMA cache_size=-%u", config->cache_mib * 1024u);
    execute(db, sql);
    (void)snprintf(wanted, sizeof wanted, "-%u", config->cache_mib * 1024u);
    check_setting(db, "PRAGMA cache_size", wanted);

    execute(db, "CREATE TABLE accounts(id INTEGER PRIMARY KEY, name TEXT NOT NULL,"
                " balance INTEGER NOT NULL)");
    check_setting(db, "PRAGMA page_size", "8192");
    sqlite3_stmt *insert = prepare(db, "INSERT INTO accounts VALUES(?1, ?2, ?3)");
    for (uint64_t id = 0; id < config->rows;) {
        const uint64_t end = id + 1000 < config->rows ? id + 1000 : config->rows;
        execute(db, "BEGIN");
        for (; id < end; id++) {
            char name[NAME_BYTES];
            name_of(id, name);
            sqlite3_bind_int64(insert, 1, (int64_t)id);
            sqlite3_bind_text(insert, 2, name, -1, SQLITE_TRANSIENT);
            sqlite3_bind_int64(insert, 3, balance_of(id));
            expect(db, sqlite3_step(insert), SQLITE_DONE, "insert");
            expect(db, sqlite3_reset(insert), SQLITE_OK, "reset insert");
        }
        execute(db, "COMMIT");
    }
    expect(db, sqlite3_finalize(insert), SQLITE_OK, "finalize insert");
    execute(db, "PRAGMA wal_checkpoint(TRUNCATE)");
    return db;
}

static int compare_u64(const void *a, const void *b) {
    const uint64_t x = *(const uint64_t *)a, y = *(const uint64_t *)b;
    return (x > y) - (x < y);
}

static int compare_f64(const void *a, const void *b) {
    const double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

// Nearest rank, as in sqlbench.
static uint64_t percentile(const uint64_t *sorted, unsigned count, unsigned pct) {
    unsigned rank = (count * pct + 99) / 100;
    return sorted[(rank ? rank : 1) - 1];
}

static Trial summarize(uint64_t *latencies, unsigned count) {
    long double total = 0;
    for (unsigned i = 0; i < count; i++) total += latencies[i];
    qsort(latencies, count, sizeof *latencies, compare_u64);
    return (Trial){(double)(total / count), percentile(latencies, count, 50),
                   percentile(latencies, count, 99)};
}

static Result *result_for(const char *workload, const char *path, unsigned ops) {
    for (unsigned i = 0; i < result_count; i++)
        if (strcmp(results[i].workload, workload) == 0 && strcmp(results[i].path, path) == 0)
            return &results[i];
    Result *result = &results[result_count++];
    *result = (Result){.workload = workload, .path = path, .ops = ops};
    return result;
}

static void record(const char *workload, const char *path, unsigned trial, const Config *config,
                   unsigned ops, uint64_t *latencies) {
    const Trial summary = summarize(latencies, ops);
    fprintf(stderr, "trial,%s,%s,%u,%" PRIu64 ",%u,%.1f,%" PRIu64 ",%" PRIu64 "\n", workload,
            path, trial, config->rows, ops, summary.mean_ns, summary.p50_ns, summary.p99_ns);
    Result *result = result_for(workload, path, ops);
    result->trials[result->count++] = summary;
}

static void print_median(const Result *result, uint64_t rows) {
    double means[64];
    uint64_t p50[64], p99[64];
    const unsigned n = result->count;
    for (unsigned i = 0; i < n; i++) {
        means[i] = result->trials[i].mean_ns;
        p50[i] = result->trials[i].p50_ns;
        p99[i] = result->trials[i].p99_ns;
    }
    qsort(means, n, sizeof *means, compare_f64);
    qsort(p50, n, sizeof *p50, compare_u64);
    qsort(p99, n, sizeof *p99, compare_u64);
    const double mean = n % 2 ? means[n / 2] : (means[n / 2 - 1] + means[n / 2]) / 2;
    printf("%s,%s,%" PRIu64 ",%u,%.1f,%" PRIu64 ",%" PRIu64 "\n", result->workload, result->path,
           rows, result->ops, mean, p50[n / 2], p99[n / 2]);
}

// Returns a statement ready to step: the prepared one rebound, or a fresh one from `text`.
static sqlite3_stmt *statement(sqlite3 *db, sqlite3_stmt *prepared, const char *text) {
    return prepared ? prepared : prepare(db, text);
}

static void release(sqlite3 *db, sqlite3_stmt *prepared, sqlite3_stmt *stmt) {
    if (prepared) {
        expect(db, sqlite3_reset(stmt), SQLITE_OK, "reset");
        expect(db, sqlite3_clear_bindings(stmt), SQLITE_OK, "clear bindings");
    } else {
        expect(db, sqlite3_finalize(stmt), SQLITE_OK, "finalize");
    }
}

static void point_read(sqlite3 *db, sqlite3_stmt *prepared, uint64_t id, int64_t balance) {
    char sql[SQL_BYTES];
    if (!prepared)
        (void)snprintf(sql, sizeof sql, "SELECT id, name, balance FROM accounts WHERE id = %" PRIu64,
                       id);
    sqlite3_stmt *stmt = statement(db, prepared, sql);
    if (prepared) sqlite3_bind_int64(stmt, 1, (int64_t)id);
    expect(db, sqlite3_step(stmt), SQLITE_ROW, "point read");
    check_row(stmt, id, balance);
    expect(db, sqlite3_step(stmt), SQLITE_DONE, "point read end");
    release(db, prepared, stmt);
}

static void run(sqlite3 *db, const Config *config, int prepared_mode) {
    const char *path = prepared_mode ? "sqlite_prepared" : "sqlite_unprepared";
    sqlite3_stmt *point = NULL, *range = NULL, *update = NULL;
    if (prepared_mode) {
        point = prepare(db, "SELECT id, name, balance FROM accounts WHERE id = ?");
        range = prepare(db, "SELECT id, name, balance FROM accounts WHERE id >= ? AND id < ?");
        update = prepare(db, "UPDATE accounts SET balance = ? WHERE id = ?");
    }
    const unsigned most = config->read_ops > config->update_ops ? config->read_ops
                                                                 : config->update_ops;
    uint64_t *keys = malloc(most * sizeof *keys), *latencies = malloc(most * sizeof *latencies);
    if (!keys || !latencies) die("out of memory", NULL);
    char sql[SQL_BYTES];

    for (unsigned trial = 0; trial < config->trials; trial++) {
        draw(0x1000 + trial, config->rows, config->read_ops, keys);
        for (unsigned i = 0; i < config->read_ops; i++) {
            const uint64_t started = now_ns();
            point_read(db, point, keys[i], balance_of(keys[i]));
            latencies[i] = now_ns() - started;
        }
        record("point_read", path, trial, config, config->read_ops, latencies);

        draw(0x2000 + trial, config->rows - READ_SPAN, config->read_ops, keys);
        for (unsigned i = 0; i < config->read_ops; i++) {
            const uint64_t start = keys[i], started = now_ns();
            if (!range)
                (void)snprintf(sql, sizeof sql,
                               "SELECT id, name, balance FROM accounts WHERE id >= %" PRIu64
                               " AND id < %" PRIu64, start, start + READ_SPAN);
            sqlite3_stmt *stmt = statement(db, range, sql);
            if (range) {
                sqlite3_bind_int64(stmt, 1, (int64_t)start);
                sqlite3_bind_int64(stmt, 2, (int64_t)(start + READ_SPAN));
            }
            uint64_t count = 0;
            int rc;
            while ((rc = sqlite3_step(stmt)) == SQLITE_ROW) {
                check_row(stmt, start + count, balance_of(start + count));
                count++;
            }
            expect(db, rc, SQLITE_DONE, "range read");
            if (count != READ_SPAN) die("range returned the wrong row count", path);
            release(db, range, stmt);
            latencies[i] = now_ns() - started;
        }
        record("range_read", path, trial, config, config->read_ops, latencies);
    }

    for (unsigned trial = 0; trial < config->trials; trial++) {
        draw(0x3000 + trial, config->rows, config->update_ops, keys);
        for (unsigned i = 0; i < config->update_ops; i++) {
            const int64_t balance = update_balance(trial, i);
            const uint64_t started = now_ns();
            if (!update)
                (void)snprintf(sql, sizeof sql,
                               "UPDATE accounts SET balance = %" PRId64 " WHERE id = %" PRIu64,
                               balance, keys[i]);
            sqlite3_stmt *stmt = statement(db, update, sql);
            if (update) {
                sqlite3_bind_int64(stmt, 1, balance);
                sqlite3_bind_int64(stmt, 2, (int64_t)keys[i]);
            }
            expect(db, sqlite3_step(stmt), SQLITE_DONE, "update");
            if (sqlite3_changes(db) != 1) die("update did not change one row", path);
            release(db, update, stmt);
            latencies[i] = now_ns() - started;
        }
        // Last write per id wins: check each updated id against its final value.
        for (unsigned i = 0; i < config->update_ops; i++) {
            unsigned last = i;
            for (unsigned j = i + 1; j < config->update_ops; j++)
                if (keys[j] == keys[i]) last = j;
            point_read(db, NULL, keys[i], update_balance(trial, last));
        }
        record("update_one", path, trial, config, config->update_ops, latencies);
    }

    if (prepared_mode) {
        expect(db, sqlite3_finalize(point), SQLITE_OK, "finalize point");
        expect(db, sqlite3_finalize(range), SQLITE_OK, "finalize range");
        expect(db, sqlite3_finalize(update), SQLITE_OK, "finalize update");
    }
    free(keys);
    free(latencies);
}

static unsigned parse_unsigned(const char *flag, const char *text) {
    char *end = NULL;
    const unsigned long value = text ? strtoul(text, &end, 10) : 0;
    if (!text || *end || value == 0 || value > 100000000ul) die("invalid value for", flag);
    return (unsigned)value;
}

static void remove_fixture(const char *db_path) {
    static const char *suffixes[] = {"", "-wal", "-shm"};
    char file[MAX_PATH + 48];
    for (unsigned i = 0; i < 3; i++) {
        (void)snprintf(file, sizeof file, "%s%s", db_path, suffixes[i]);
        remove(file);
    }
}

int main(int argc, char **argv) {
    Config config = {100000, 3, 10000, 300, 16, "unspecified (see env CSV from bench-env.ps1)"};
    for (int i = 1; i < argc; i += 2) {
        const char *flag = argv[i], *value = i + 1 < argc ? argv[i + 1] : NULL;
        if (strcmp(flag, "--rows") == 0) config.rows = parse_unsigned(flag, value);
        else if (strcmp(flag, "--trials") == 0) config.trials = parse_unsigned(flag, value);
        else if (strcmp(flag, "--ops") == 0) config.read_ops = parse_unsigned(flag, value);
        else if (strcmp(flag, "--update-ops") == 0) config.update_ops = parse_unsigned(flag, value);
        else if (strcmp(flag, "--cache-mib") == 0) config.cache_mib = parse_unsigned(flag, value);
        else if (strcmp(flag, "--device-label") == 0 && value) config.device_label = value;
        else die("unknown or incomplete flag", flag);
    }
    if (config.rows <= READ_SPAN) die("--rows must exceed the range span", NULL);
    if (config.trials > 64) die("--trials must be at most 64", NULL);
    const char *work_dir = getenv("PINBENCH_WORK_DIR");
#ifdef _WIN32
    DWORD attributes = work_dir ? GetFileAttributesA(work_dir) : INVALID_FILE_ATTRIBUTES;
    if (attributes == INVALID_FILE_ATTRIBUTES || !(attributes & FILE_ATTRIBUTE_DIRECTORY))
        die("PINBENCH_WORK_DIR must name an existing directory", work_dir);
    LARGE_INTEGER qpf;
    QueryPerformanceFrequency(&qpf);
    frequency = qpf.QuadPart;
    unsigned long pid = GetCurrentProcessId();
#else
    struct stat st;
    if (!work_dir || stat(work_dir, &st) || !S_ISDIR(st.st_mode))
        die("PINBENCH_WORK_DIR must name an existing directory", work_dir);
    unsigned long pid = (unsigned long)getpid();
#endif

    char scratch[MAX_PATH];
    const int scratch_length = snprintf(scratch, sizeof scratch, "%s" PATH_SEP "sqlite-sqlbench-%lu-%llu",
                                        work_dir, pid, (unsigned long long)now_ns());
    if (scratch_length < 0 || scratch_length >= MAX_PATH - 32)
        die("PINBENCH_WORK_DIR is too long", work_dir);
#ifdef _WIN32
    if (!CreateDirectoryA(scratch, NULL)) die("cannot create scratch directory", scratch);
#else
    if (mkdir(scratch, 0700)) die("cannot create scratch directory", scratch);
#endif

    printf("# sqlite-sqlbench (SQLite counterpart of sqlbench)\n");
    printf("# sqlite=%s source_id=%s\n", sqlite3_libversion(), sqlite3_sourceid());
    printf("# journal_mode=wal synchronous=full page_size=8192\n");
    printf("# work_dir=%s\n# device=%s\n", work_dir, config.device_label);
    printf("# cache_mib=%u rows=%" PRIu64 " trials=%u read_ops=%u update_ops=%u\n",
           config.cache_mib, config.rows, config.trials, config.read_ops, config.update_ops);
    printf("workload,path,rows,ops,ns_per_op,p50_ns,p99_ns\n");
    fprintf(stderr, "trial,workload,path,index,rows,ops,ns_per_op,p50_ns,p99_ns\n");

    for (int prepared_mode = 0; prepared_mode < 2; prepared_mode++) {
        char db_path[MAX_PATH + 32];
        const int length = snprintf(db_path, sizeof db_path, "%s" PATH_SEP "fixture-%d.db", scratch,
                                    prepared_mode);
        if (length < 0 || length >= MAX_PATH) die("fixture path is too long", scratch);
        sqlite3 *db = open_fixture(db_path, &config);
        run(db, &config, prepared_mode);
        expect(db, sqlite3_close(db), SQLITE_OK, "close");
        remove_fixture(db_path);
    }
#ifdef _WIN32
    RemoveDirectoryA(scratch);
#else
    rmdir(scratch);
#endif
    for (unsigned i = 0; i < result_count; i++) print_median(&results[i], config.rows);
    return 0;
}
