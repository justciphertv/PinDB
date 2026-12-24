// SPDX-License-Identifier: MPL-2.0
// Copyright 2026 Hive Foundry LLC

// SQLite counterpart of crates/pinsql/examples/concbench.rs.
//
// Same fixture (`items` of idxbench with UNIQUE by_email(email), by_grp_score(grp, score) and
// by_score(score)), same PRNG, seeds, id partitioning, statements and row checks, and the same
// CSV columns, so its rows join with concbench output on (mode, threads). Each thread opens its
// own connection: journal_mode=WAL, synchronous=FULL, page_size=8192, busy_timeout 30 s, and
// wal_autocheckpoint=--checkpoint-frames (8168 frames approximates PinDB's 64 MiB budget, as in
// docs/LINUX_SQLITE_COMPARISON.md). Writers use autocommit UPDATE statements; SQLite admits one
// writer at a time and the others wait in the busy handler, so `conflicts` counts SQLITE_BUSY
// retries that escaped it (normally zero).
//
// Cache budget: with --cache-split 1 (default) the 16 MiB budget is divided between the
// connections of a cell, matching PinDB's one shared pool. --cache-split 0 gives every
// connection the whole budget. The header records which.
//
// Linux, with SQLite development headers:
//   gcc -O2 -std=c17 -Wall -Wextra -Werror benchmarks/sqlite-concbench.c -lsqlite3 -lpthread
//       -o sqlite-concbench
// Windows (MinGW-w64), against an amalgamation, as benchmarks/gate/run.ps1 builds it:
//   gcc -O2 -std=c17 -Wall -Wextra -Werror -DPINBENCH_SQLITE_AMALGAMATION -I<dir>
//       benchmarks/sqlite-concbench.c <dir>/sqlite3.c -o sqlite-concbench.exe
// Without -DPINBENCH_SQLITE_AMALGAMATION, Windows builds use the SDK's winsqlite3 (link
// winsqlite3.lib), whose version is the operating system's.
// Run: PINBENCH_WORK_DIR=<dir> sqlite-concbench [--rows N] [--threads 1,4,8,16] [--read-ops N]
//      [--update-ops N] [--cache-mib N] [--cache-split 0|1] [--checkpoint-frames N]
//      [--startup-trials N]
// The per-cell peak RSS comes from /proc on Linux and is left empty on Windows, where
// benchmarks/gate/run.ps1 records each process's peak working set instead.

#ifdef _WIN32
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0602 /* Windows 8: synchronization barriers */
#endif
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#define PATH_SEP "\\"
#else
#define _POSIX_C_SOURCE 200809L
#include <pthread.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#define PATH_SEP "/"
#endif
#include <inttypes.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#if defined(PINBENCH_SQLITE_AMALGAMATION) || !defined(_WIN32)
#include "sqlite3.h"
#else
#include <winsqlite/winsqlite3.h>
#endif

enum { LOAD_BATCH = 800, MAX_THREADS = 256, MAX_COUNTS = 16 };

static const char NOTE[] = "indexed-fixture-row-note";
static const char COLUMNS[] = "(id INTEGER PRIMARY KEY, email TEXT NOT NULL, grp INTEGER NOT NULL,"
                              " score INTEGER NOT NULL, note TEXT NOT NULL)";

typedef struct {
    uint64_t rows;
    unsigned threads[MAX_COUNTS], thread_count;
    unsigned read_ops, update_ops, cache_mib, cache_split, checkpoint_frames, startup_trials;
} Config;

static Config config = {100000, {1, 4, 8, 16}, 4, 20000, 200, 16, 1, 8168, 5};
static char path[4096];

static void die(const char *message, const char *detail) {
    fprintf(stderr, "error: %s%s%s\n", message, detail ? ": " : "", detail ? detail : "");
    exit(1);
}

static void check(sqlite3 *db, int actual, int wanted, const char *operation) {
    if (actual != wanted) {
        fprintf(stderr, "%s: got %d, expected %d (%s)\n", operation, actual, wanted,
                db ? sqlite3_errmsg(db) : "no connection");
        exit(1);
    }
}

static void execute(sqlite3 *db, const char *sql) {
    char *error = NULL;
    if (sqlite3_exec(db, sql, NULL, NULL, &error) != SQLITE_OK) die(sql, error);
}

static sqlite3_stmt *prepare(sqlite3 *db, const char *sql) {
    sqlite3_stmt *stmt = NULL;
    check(db, sqlite3_prepare_v2(db, sql, -1, &stmt, NULL), SQLITE_OK, sql);
    return stmt;
}

static uint64_t now_ns(void) {
#ifdef _WIN32
    static LARGE_INTEGER frequency;
    if (!frequency.QuadPart) QueryPerformanceFrequency(&frequency);
    LARGE_INTEGER counter;
    QueryPerformanceCounter(&counter);
    return (uint64_t)((double)counter.QuadPart * 1e9 / (double)frequency.QuadPart);
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000u + (uint64_t)ts.tv_nsec;
#endif
}

/* Threads and a start barrier, on both platforms. */
#ifdef _WIN32
typedef HANDLE Thread;
typedef SYNCHRONIZATION_BARRIER Barrier;
static void barrier_init(Barrier *b, unsigned count) {
    if (!InitializeSynchronizationBarrier(b, (LONG)count, -1)) die("barrier", NULL);
}
static void barrier_wait(Barrier *b) { (void)EnterSynchronizationBarrier(b, 0); }
static void barrier_destroy(Barrier *b) { (void)DeleteSynchronizationBarrier(b); }
static DWORD WINAPI thread_entry(LPVOID arg);
static void thread_start(Thread *t, void *arg) {
    *t = CreateThread(NULL, 0, thread_entry, arg, 0, NULL);
    if (!*t) die("thread", NULL);
}
static void thread_join(Thread t) {
    WaitForSingleObject(t, INFINITE);
    CloseHandle(t);
}
static unsigned long process_id(void) { return (unsigned long)GetCurrentProcessId(); }
#else
typedef pthread_t Thread;
typedef pthread_barrier_t Barrier;
static void barrier_init(Barrier *b, unsigned count) {
    if (pthread_barrier_init(b, NULL, count) != 0) die("barrier", NULL);
}
static void barrier_wait(Barrier *b) { (void)pthread_barrier_wait(b); }
static void barrier_destroy(Barrier *b) { (void)pthread_barrier_destroy(b); }
static void *thread_entry(void *arg);
static void thread_start(Thread *t, void *arg) {
    if (pthread_create(t, NULL, thread_entry, arg) != 0) die("thread", NULL);
}
static void thread_join(Thread t) { pthread_join(t, NULL); }
static unsigned long process_id(void) { return (unsigned long)getpid(); }
#endif

// The idxbench PRNG (xorshift64*), seeded with `seed | 1`.
static uint64_t below(uint64_t *state, uint64_t bound) {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    return (*state * 0x2545F4914F6CDD1Dull) % bound;
}

static uint64_t score_of(uint64_t id) { return id * 7919 % config.rows; }

// `count` ids owned by `thread` of `threads`: id % threads == thread.
static uint64_t *owned_ids(uint64_t seed, unsigned thread, unsigned threads, unsigned count) {
    uint64_t *ids = malloc(sizeof *ids * count);
    if (!ids) die("out of memory", NULL);
    const uint64_t slots = config.rows / threads;
    uint64_t state = seed | 1;
    for (unsigned i = 0; i < count; i++) ids[i] = below(&state, slots) * threads + thread;
    return ids;
}

static sqlite3 *connect(unsigned cache_kib) {
    sqlite3 *db = NULL;
    check(db, sqlite3_open_v2(path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE |
                                             SQLITE_OPEN_NOMUTEX, NULL),
          SQLITE_OK, "open");
    sqlite3_busy_timeout(db, 30000);
    execute(db, "PRAGMA page_size=8192");
    execute(db, "PRAGMA journal_mode=WAL");
    execute(db, "PRAGMA synchronous=FULL");
    char sql[128];
    (void)snprintf(sql, sizeof sql, "PRAGMA wal_autocheckpoint=%u", config.checkpoint_frames);
    execute(db, sql);
    (void)snprintf(sql, sizeof sql, "PRAGMA cache_size=-%u", cache_kib ? cache_kib : 1);
    execute(db, sql);
    return db;
}

static void load(void) {
    sqlite3 *db = connect(config.cache_mib * 1024u);
    char sql[256];
    (void)snprintf(sql, sizeof sql, "CREATE TABLE items %s", COLUMNS);
    execute(db, sql);
    execute(db, "CREATE UNIQUE INDEX by_email ON items(email)");
    execute(db, "CREATE INDEX by_grp_score ON items(grp, score)");
    execute(db, "CREATE INDEX by_score ON items(score)");
    sqlite3_stmt *insert = prepare(db, "INSERT INTO items VALUES(?1, ?2, ?3, ?4, ?5)");
    const uint64_t groups = config.rows / 16;
    for (uint64_t id = 0; id < config.rows;) {
        const uint64_t end = id + LOAD_BATCH < config.rows ? id + LOAD_BATCH : config.rows;
        execute(db, "BEGIN");
        for (; id < end; id++) {
            char email[32];
            (void)snprintf(email, sizeof email, "u%08" PRIu64 "@x.test", id);
            sqlite3_bind_int64(insert, 1, (int64_t)id);
            sqlite3_bind_text(insert, 2, email, -1, SQLITE_TRANSIENT);
            sqlite3_bind_int64(insert, 3, (int64_t)(id % groups));
            sqlite3_bind_int64(insert, 4, (int64_t)score_of(id));
            sqlite3_bind_text(insert, 5, NOTE, -1, SQLITE_STATIC);
            check(db, sqlite3_step(insert), SQLITE_DONE, "load insert");
            sqlite3_reset(insert);
        }
        execute(db, "COMMIT");
    }
    sqlite3_finalize(insert);
    execute(db, "PRAGMA wal_checkpoint(TRUNCATE)");
    check(db, sqlite3_close(db), SQLITE_OK, "close after load");
}

static void reset_peak_rss(void) {
#ifndef _WIN32
    FILE *f = fopen("/proc/self/clear_refs", "w");
    if (f) {
        fputs("5", f);
        fclose(f);
    }
#endif
}

static void peak_rss_kib(char *out, size_t size) {
    out[0] = '\0';
    FILE *f = fopen("/proc/self/status", "r");
    if (!f) return;
    char line[256];
    while (fgets(line, sizeof line, f)) {
        unsigned long kib;
        if (sscanf(line, "VmHWM: %lu", &kib) == 1) {
            (void)snprintf(out, size, "%lu", kib);
            break;
        }
    }
    fclose(f);
}

typedef struct {
    int reader;
    unsigned cache_kib;
    uint64_t *ids;
    unsigned count;
    uint64_t *latencies;
    uint64_t conflicts, finished_ns;
} Worker;

static Barrier barrier;
static atomic_uint_fast64_t next_score;

static void run_worker(void *arg) {
    Worker *w = arg;
    sqlite3 *db = connect(w->cache_kib);
    sqlite3_stmt *stmt = prepare(db, w->reader ? "SELECT id, score FROM items WHERE id = ?1"
                                               : "UPDATE items SET score = ?2 WHERE id = ?1");
    barrier_wait(&barrier);
    for (unsigned i = 0; i < w->count; i++) {
        const uint64_t id = w->ids[i];
        uint64_t score = 0;
        if (!w->reader) score = (uint64_t)atomic_fetch_add(&next_score, 1);
        const uint64_t started = now_ns();
        sqlite3_bind_int64(stmt, 1, (int64_t)id);
        if (w->reader) {
            check(db, sqlite3_step(stmt), SQLITE_ROW, "read step");
            const uint64_t got_id = (uint64_t)sqlite3_column_int64(stmt, 0);
            const uint64_t got_score = (uint64_t)sqlite3_column_int64(stmt, 1);
            // Updated rows carry scores at or above `rows`; untouched rows keep the fixture's.
            if (got_id != id || (got_score < config.rows && got_score != score_of(id)))
                die("wrong row", NULL);
            check(db, sqlite3_step(stmt), SQLITE_DONE, "read end");
        } else {
            sqlite3_bind_int64(stmt, 2, (int64_t)score);
            int rc;
            while ((rc = sqlite3_step(stmt)) == SQLITE_BUSY) {
                w->conflicts++;
                sqlite3_reset(stmt);
            }
            check(db, rc, SQLITE_DONE, "update step");
            if (sqlite3_changes(db) != 1) die("update changed no row", NULL);
        }
        sqlite3_reset(stmt);
        w->latencies[i] = now_ns() - started;
    }
    w->finished_ns = now_ns();
    sqlite3_finalize(stmt);
    check(db, sqlite3_close(db), SQLITE_OK, "close worker");
}

#ifdef _WIN32
static DWORD WINAPI thread_entry(LPVOID arg) {
    run_worker(arg);
    return 0;
}
#else
static void *thread_entry(void *arg) {
    run_worker(arg);
    return NULL;
}
#endif

static int compare_u64(const void *a, const void *b) {
    const uint64_t x = *(const uint64_t *)a, y = *(const uint64_t *)b;
    return (x > y) - (x < y);
}

static uint64_t pick(const uint64_t *sorted, size_t n, size_t pct) {
    size_t rank = (n * pct + 99) / 100;
    return sorted[(rank ? rank : 1) - 1];
}

static void emit(const char *mode, unsigned threads, Worker *workers, unsigned first, unsigned end,
                 uint64_t started, const char *rss) {
    size_t total = 0;
    uint64_t last = started, conflicts = 0;
    for (unsigned t = first; t < end; t++) {
        total += workers[t].count;
        conflicts += workers[t].conflicts;
        if (workers[t].finished_ns > last) last = workers[t].finished_ns;
    }
    uint64_t *all = malloc(sizeof *all * total);
    if (!all) die("out of memory", NULL);
    size_t at = 0;
    for (unsigned t = first; t < end; t++) {
        memcpy(all + at, workers[t].latencies, sizeof *all * workers[t].count);
        at += workers[t].count;
    }
    qsort(all, total, sizeof *all, compare_u64);
    const double seconds = (double)(last - started) / 1e9;
    printf("%s,%u,%zu,%.1f,%" PRIu64 ",%" PRIu64 ",%s,%" PRIu64 "\n", mode, threads, total,
           (double)total / seconds, pick(all, total, 50), pick(all, total, 99), rss, conflicts);
    free(all);
}

static void cell(unsigned readers, unsigned writers, uint64_t seed, const char *mode,
                 unsigned threads) {
    const unsigned total = readers + writers;
    Worker workers[MAX_THREADS];
    Thread handles[MAX_THREADS];
    const unsigned cache_kib = config.cache_mib * 1024u / (config.cache_split ? total : 1u);
    for (unsigned t = 0; t < total; t++) {
        Worker *w = &workers[t];
        w->reader = t < readers;
        w->cache_kib = cache_kib;
        w->count = w->reader ? config.read_ops : config.update_ops;
        w->ids = owned_ids(seed + (uint64_t)t * 131, t, total, w->count);
        w->latencies = malloc(sizeof *w->latencies * w->count);
        if (!w->latencies) die("out of memory", NULL);
        w->conflicts = 0;
    }
    reset_peak_rss();
    barrier_init(&barrier, total + 1);
    for (unsigned t = 0; t < total; t++) thread_start(&handles[t], &workers[t]);
    barrier_wait(&barrier);
    const uint64_t started = now_ns();
    for (unsigned t = 0; t < total; t++) thread_join(handles[t]);
    barrier_destroy(&barrier);
    char rss[32];
    peak_rss_kib(rss, sizeof rss);
    if (readers && writers) {
        emit("mixed_reads", threads, workers, 0, readers, started, rss);
        emit("mixed_writes", threads, workers, readers, total, started, rss);
    } else {
        emit(mode, threads, workers, 0, total, started, rss);
    }
    for (unsigned t = 0; t < total; t++) {
        free(workers[t].ids);
        free(workers[t].latencies);
    }
}

static void startup(void) {
    uint64_t opens[64], firsts[64], totals[64];
    for (unsigned trial = 0; trial < config.startup_trials; trial++) {
        uint64_t started = now_ns();
        sqlite3 *db = connect(config.cache_mib * 1024u);
        opens[trial] = now_ns() - started;
        started = now_ns();
        sqlite3_stmt *stmt = prepare(db, "SELECT id, score FROM items WHERE id = ?1");
        sqlite3_bind_int64(stmt, 1, (int64_t)(config.rows / 2));
        check(db, sqlite3_step(stmt), SQLITE_ROW, "startup read");
        sqlite3_finalize(stmt);
        firsts[trial] = now_ns() - started;
        totals[trial] = opens[trial] + firsts[trial];
        check(db, sqlite3_close(db), SQLITE_OK, "close startup");
    }
    const char *names[] = {"startup_open", "startup_first_read", "startup_to_first_row"};
    uint64_t *values[] = {opens, firsts, totals};
    for (int k = 0; k < 3; k++) {
        const unsigned n = config.startup_trials;
        double mean = 0;
        for (unsigned i = 0; i < n; i++) mean += (double)values[k][i];
        qsort(values[k], n, sizeof(uint64_t), compare_u64);
        printf("%s,1,%u,%.1f,%" PRIu64 ",%" PRIu64 ",,0\n", names[k], n, mean / n,
               values[k][n / 2], values[k][n - 1]);
    }
}

static unsigned long parse_unsigned(const char *flag, const char *value) {
    char *end = NULL;
    const unsigned long parsed = strtoul(value, &end, 10);
    if (!value[0] || *end) die("invalid value for", flag);
    return parsed;
}

int main(int argc, char **argv) {
    for (int i = 1; i + 1 < argc; i += 2) {
        const char *flag = argv[i], *value = argv[i + 1];
        if (strcmp(flag, "--threads") == 0) {
            config.thread_count = 0;
            char copy[256];
            (void)snprintf(copy, sizeof copy, "%s", value);
            for (char *part = strtok(copy, ","); part; part = strtok(NULL, ",")) {
                if (config.thread_count == MAX_COUNTS) die("too many thread counts", NULL);
                const unsigned long n = parse_unsigned(flag, part);
                if (n == 0 || n > MAX_THREADS) die("thread count out of range", part);
                config.threads[config.thread_count++] = (unsigned)n;
            }
        } else if (strcmp(flag, "--rows") == 0) config.rows = parse_unsigned(flag, value);
        else if (strcmp(flag, "--read-ops") == 0) config.read_ops = (unsigned)parse_unsigned(flag, value);
        else if (strcmp(flag, "--update-ops") == 0) config.update_ops = (unsigned)parse_unsigned(flag, value);
        else if (strcmp(flag, "--cache-mib") == 0) config.cache_mib = (unsigned)parse_unsigned(flag, value);
        else if (strcmp(flag, "--cache-split") == 0) config.cache_split = (unsigned)parse_unsigned(flag, value);
        else if (strcmp(flag, "--checkpoint-frames") == 0)
            config.checkpoint_frames = (unsigned)parse_unsigned(flag, value);
        else if (strcmp(flag, "--startup-trials") == 0)
            config.startup_trials = (unsigned)parse_unsigned(flag, value);
        else die("unknown flag", flag);
    }
    if (config.rows < 10000 || config.rows % 16 || config.rows % 7919 == 0)
        die("--rows must be at least 10000, a multiple of 16, coprime with 7919", NULL);
    if (!config.read_ops || !config.update_ops || !config.startup_trials || config.startup_trials > 64)
        die("--read-ops, --update-ops and --startup-trials (at most 64) must be positive", NULL);
    const char *work = getenv("PINBENCH_WORK_DIR");
    if (!work) die("set PINBENCH_WORK_DIR", NULL);
    (void)snprintf(path, sizeof path, "%s" PATH_SEP "concbench-sqlite-%lu-%" PRIu64 ".db", work,
                   process_id(), now_ns());
    if (!sqlite3_threadsafe()) die("SQLite was built without thread support", NULL);

    printf("# concbench engine=sqlite version=%s rows=%" PRIu64 " threads=", sqlite3_libversion(),
           config.rows);
    for (unsigned i = 0; i < config.thread_count; i++)
        printf("%s%u", i ? "," : "", config.threads[i]);
    printf(" read_ops=%u update_ops=%u cache_mib=%u cache_split=%u checkpoint_frames=%u\n",
           config.read_ops, config.update_ops, config.cache_mib, config.cache_split,
           config.checkpoint_frames);
    printf("mode,threads,ops,per_s,p50_ns,p99_ns,peak_rss_kib,conflicts\n");
    load();
    startup();
    atomic_store(&next_score, config.rows);
    for (unsigned index = 0; index < config.thread_count; index++) {
        const unsigned n = config.threads[index];
        const uint64_t seed = 0xC00000u + (uint64_t)index * 7;
        cell(n, 0, seed, "readers", n);
        cell(0, n, seed, "writers", n);
        if (n >= 2) cell(n / 2, n - n / 2, seed, "mixed", n);
        fflush(stdout);
    }
    char extra[4200];
    const char *suffixes[] = {"", "-wal", "-shm"};
    for (int k = 0; k < 3; k++) {
        (void)snprintf(extra, sizeof extra, "%s%s", path, suffixes[k]);
        (void)remove(extra);
    }
    return 0;
}
