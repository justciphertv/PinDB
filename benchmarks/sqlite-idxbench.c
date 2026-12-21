// SPDX-License-Identifier: MPL-2.0
// Copyright 2026 Hive Foundry LLC

// SQLite counterpart of crates/pinsql/examples/idxbench.rs.
//
// Same fixture (`items` with UNIQUE by_email(email), by_grp_score(grp, score), by_score(score),
// and the unindexed `plain`), same rows, same PRNG and seeds, same statements, same checks of
// every returned row and the same CSV columns, so its rows join with idxbench output on
// (workload, rows, ops). Statements are prepared once, then bound, stepped and reset per
// operation (path `sqlite_prepared`). journal_mode=WAL, synchronous=FULL, page_size=8192.
//
// Build (MinGW-w64, Windows SDK SQLite), as benchmarks/sqlite-sqlbench.c:
//   gcc -O2 -std=c17 -Wall -Wextra -Werror -I<dir with winsqlite/winsqlite3.h>
//       benchmarks/sqlite-idxbench.c "<SDK>/Lib/<ver>/um/x64/winsqlite3.lib" -o sqlite-idxbench.exe
// Linux with SQLite development headers: gcc -O2 -std=c17 -Wall -Wextra -Werror
//     benchmarks/sqlite-idxbench.c -lsqlite3 -o sqlite-idxbench
// Run: PINBENCH_WORK_DIR=<dir> sqlite-idxbench.exe [--rows N] [--trials T] [--ops N]
//      [--update-ops N] [--insert-batches N] [--cache-mib N] [--checkpoint-frames N]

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
 * -DPINBENCH_SQLITE_AMALGAMATION -I<amalgamation dir> and sqlite3.c on the command line. */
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

enum { INSERT_BATCH = 500, LOAD_BATCH = 800, MAX_TRIALS = 64, MAX_RESULTS = 16 };

static const char NOTE[] = "indexed-fixture-row-note";

typedef struct {
    uint64_t rows;
    unsigned trials, ops, update_ops, insert_batches, cache_mib;
} Config;

typedef struct {
    double mean_ns;
    uint64_t p50_ns, p99_ns;
} Trial;

typedef struct {
    const char *workload;
    unsigned ops;
    Trial trials[MAX_TRIALS];
    unsigned count;
} Result;

static Result results[MAX_RESULTS];
static unsigned result_count;
#ifdef _WIN32
static LONGLONG frequency;
#endif
static uint64_t groups, inverse;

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

static void reset(sqlite3 *db, sqlite3_stmt *stmt) {
    expect(db, sqlite3_reset(stmt), SQLITE_OK, "reset");
    expect(db, sqlite3_clear_bindings(stmt), SQLITE_OK, "clear bindings");
}

// The idxbench PRNG (xorshift64*), seeded with `seed | 1`.
static uint64_t below(uint64_t *state, uint64_t bound) {
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    return (*state * UINT64_C(0x2545F4914F6CDD1D)) % bound;
}

static uint64_t now_ns(void) {
#ifdef _WIN32
    LARGE_INTEGER counter;
    QueryPerformanceCounter(&counter);
    return (uint64_t)((double)counter.QuadPart * 1e9 / (double)frequency);
#else
    struct timespec t;
    if (clock_gettime(CLOCK_MONOTONIC, &t)) die("clock_gettime", NULL);
    return (uint64_t)t.tv_sec * UINT64_C(1000000000) + t.tv_nsec;
#endif
}

static uint64_t grp_of(uint64_t id) { return id % groups; }
static uint64_t score_of(uint64_t id, uint64_t rows) { return id * 7919 % rows; }
static uint64_t id_of_score(uint64_t score, uint64_t rows) {
    return (uint64_t)((unsigned __int128)score * inverse % rows);
}

static uint64_t modular_inverse(int64_t a, int64_t n) {
    int64_t t = 0, new_t = 1, r = n, new_r = a;
    while (new_r != 0) {
        const int64_t q = r / new_r, tt = t - q * new_t, rr = r - q * new_r;
        t = new_t; new_t = tt; r = new_r; new_r = rr;
    }
    return (uint64_t)(t < 0 ? t + n : t);
}

static void email_of(uint64_t id, char out[32]) {
    (void)snprintf(out, 32, "u%08" PRIu64 "@x.test", id);
}

typedef struct {
    uint64_t id, score;
} Pair;

static int compare_pair(const void *a, const void *b) {
    const Pair *x = a, *y = b;
    if (x->id != y->id) return (x->id > y->id) - (x->id < y->id);
    return (x->score > y->score) - (x->score < y->score);
}

static int compare_u64(const void *a, const void *b) {
    const uint64_t x = *(const uint64_t *)a, y = *(const uint64_t *)b;
    return (x > y) - (x < y);
}

static int compare_f64(const void *a, const void *b) {
    const double x = *(const double *)a, y = *(const double *)b;
    return (x > y) - (x < y);
}

static Trial summarize(uint64_t *latencies, unsigned count) {
    long double total = 0;
    for (unsigned i = 0; i < count; i++) total += latencies[i];
    qsort(latencies, count, sizeof *latencies, compare_u64);
    unsigned r50 = (count * 50 + 99) / 100, r99 = (count * 99 + 99) / 100;
    return (Trial){(double)(total / count), latencies[(r50 ? r50 : 1) - 1],
                   latencies[(r99 ? r99 : 1) - 1]};
}

static void record(const char *workload, unsigned trial, unsigned ops, uint64_t *latencies) {
    const Trial t = summarize(latencies, ops);
    fprintf(stderr, "trial,%s,sqlite_prepared,%u,%u,%.1f,%" PRIu64 ",%" PRIu64 "\n", workload,
            trial, ops, t.mean_ns, t.p50_ns, t.p99_ns);
    Result *r = NULL;
    for (unsigned i = 0; i < result_count; i++)
        if (strcmp(results[i].workload, workload) == 0) r = &results[i];
    if (!r) {
        if (result_count == MAX_RESULTS) die("too many results", workload);
        r = &results[result_count++];
        *r = (Result){.workload = workload, .ops = ops};
    }
    r->trials[r->count++] = t;
}

// Median as idxbench computes it: the upper middle after sorting.
static void print_median(const Result *r, uint64_t rows) {
    double means[MAX_TRIALS];
    uint64_t p50[MAX_TRIALS], p99[MAX_TRIALS];
    for (unsigned i = 0; i < r->count; i++) {
        means[i] = r->trials[i].mean_ns;
        p50[i] = r->trials[i].p50_ns;
        p99[i] = r->trials[i].p99_ns;
    }
    qsort(means, r->count, sizeof *means, compare_f64);
    qsort(p50, r->count, sizeof *p50, compare_u64);
    qsort(p99, r->count, sizeof *p99, compare_u64);
    const unsigned m = r->count / 2;
    printf("%s,sqlite_prepared,%" PRIu64 ",%u,%.1f,%" PRIu64 ",%" PRIu64 "\n", r->workload, rows,
           r->ops, means[m], p50[m], p99[m]);
}

static const char COLUMNS[] = "(id INTEGER PRIMARY KEY, email TEXT NOT NULL, grp INTEGER NOT NULL,"
                              " score INTEGER NOT NULL, note TEXT NOT NULL)";

// WAL frames appended by the most recent commit. Installing a WAL hook replaces SQLite's
// automatic checkpoint. Preserve the default unless matching another engine's WAL budget.
static int checkpoint_frames = 1000;
static int wal_frames_last = 0, wal_frames_commit = 0;

static int frame_hook(void *arg, sqlite3 *db, const char *name, int pages) {
    (void)arg;
    wal_frames_commit = pages > wal_frames_last ? pages - wal_frames_last : pages;
    wal_frames_last = pages;
    if (pages >= checkpoint_frames) (void)sqlite3_wal_checkpoint_v2(db, name, SQLITE_CHECKPOINT_PASSIVE, NULL, NULL);
    return SQLITE_OK;
}

static sqlite3 *open_fixture(const char *path, uint64_t rows, unsigned cache_mib) {
    sqlite3 *db = NULL;
    expect(db, sqlite3_open_v2(path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, NULL),
           SQLITE_OK, "open");
    execute(db, "PRAGMA page_size=8192");
    execute(db, "PRAGMA journal_mode=WAL");
    execute(db, "PRAGMA synchronous=FULL");
    sqlite3_wal_hook(db, frame_hook, NULL);
    char sql[256];
    (void)snprintf(sql, sizeof sql, "PRAGMA cache_size=-%u", cache_mib * 1024u);
    execute(db, sql);
    (void)snprintf(sql, sizeof sql, "CREATE TABLE items %s", COLUMNS);
    execute(db, sql);
    (void)snprintf(sql, sizeof sql, "CREATE TABLE plain %s", COLUMNS);
    execute(db, sql);
    execute(db, "CREATE UNIQUE INDEX by_email ON items(email)");
    execute(db, "CREATE INDEX by_grp_score ON items(grp, score)");
    execute(db, "CREATE INDEX by_score ON items(score)");
    const char *tables[] = {"items", "plain"};
    for (int t = 0; t < 2; t++) {
        (void)snprintf(sql, sizeof sql, "INSERT INTO %s VALUES(?1, ?2, ?3, ?4, ?5)", tables[t]);
        sqlite3_stmt *insert = prepare(db, sql);
        for (uint64_t id = 0; id < rows;) {
            const uint64_t end = id + LOAD_BATCH < rows ? id + LOAD_BATCH : rows;
            execute(db, "BEGIN");
            for (; id < end; id++) {
                char email[32];
                email_of(id, email);
                sqlite3_bind_int64(insert, 1, (int64_t)id);
                sqlite3_bind_text(insert, 2, email, -1, SQLITE_TRANSIENT);
                sqlite3_bind_int64(insert, 3, (int64_t)grp_of(id));
                sqlite3_bind_int64(insert, 4, (int64_t)score_of(id, rows));
                sqlite3_bind_text(insert, 5, NOTE, -1, SQLITE_STATIC);
                expect(db, sqlite3_step(insert), SQLITE_DONE, "load insert");
                reset(db, insert);
            }
            execute(db, "COMMIT");
        }
        expect(db, sqlite3_finalize(insert), SQLITE_OK, "finalize load");
    }
    execute(db, "PRAGMA wal_checkpoint(TRUNCATE)");
    return db;
}

typedef struct {
    const char *name, *sql;
    unsigned ops;
} Read;

// One drawn read: bound parameters and the expected rows, sorted.
typedef struct {
    int64_t params[2];
    int nparams;
    char email[32];
    Pair *expect;
    unsigned count;
} Op;

static void operation(const char *name, uint64_t draw, uint64_t rows, Op *op) {
    op->nparams = 1;
    op->email[0] = 0;
    if (strcmp(name, "pk_point") == 0 || strcmp(name, "unique_point") == 0) {
        op->params[0] = (int64_t)draw;
        if (name[0] == 'u') email_of(draw, op->email);
        op->count = 1;
        op->expect = malloc(sizeof(Pair));
        if (!op->expect) die("out of memory", NULL);
        op->expect[0] = (Pair){draw, score_of(draw, rows)};
    } else if (strcmp(name, "prefix_eq16") == 0 || strcmp(name, "composite_eq_range") == 0) {
        const uint64_t g = draw % groups, limit = rows / 2;
        const int composite = name[0] == 'c';
        op->params[0] = (int64_t)g;
        if (composite) {
            op->params[1] = (int64_t)limit;
            op->nparams = 2;
        }
        op->expect = malloc(16 * sizeof(Pair));
        if (!op->expect) die("out of memory", NULL);
        op->count = 0;
        for (uint64_t k = 0; k < 16; k++) {
            const uint64_t id = g + k * groups, s = score_of(id, rows);
            if (!composite || s < limit) op->expect[op->count++] = (Pair){id, s};
        }
    } else {
        const uint64_t span = strcmp(name, "range32") == 0 ? 32 : 1024;
        const uint64_t start = draw % (rows - span);
        op->params[0] = (int64_t)start;
        op->params[1] = (int64_t)(start + span);
        op->nparams = 2;
        op->expect = malloc(span * sizeof(Pair));
        if (!op->expect) die("out of memory", NULL);
        op->count = (unsigned)span;
        for (uint64_t s = start; s < start + span; s++)
            op->expect[s - start] = (Pair){id_of_score(s, rows), s};
    }
    qsort(op->expect, op->count, sizeof(Pair), compare_pair);
}

static void run_reads(sqlite3 *db, const Config *c) {
    const unsigned few = c->ops / 10 ? c->ops / 10 : 1;
    const Read reads[] = {
        {"pk_point", "SELECT id, score FROM items WHERE id = ?1", c->ops},
        {"unique_point", "SELECT id, score FROM items WHERE email = ?1", c->ops},
        {"prefix_eq16", "SELECT id, score FROM items WHERE grp = ?1", c->ops},
        {"composite_eq_range", "SELECT id, score FROM items WHERE grp = ?1 AND score < ?2", c->ops},
        {"range32", "SELECT id, score FROM items WHERE score >= ?1 AND score < ?2", c->ops},
        {"range1024", "SELECT id, score FROM items WHERE score >= ?1 AND score < ?2", few},
    };
    Op *ops = malloc(c->ops * sizeof *ops);
    uint64_t *latencies = malloc(c->ops * sizeof *latencies);
    Pair *got = malloc(1024 * sizeof *got);
    if (!ops || !latencies || !got) die("out of memory", NULL);
    for (size_t r = 0; r < sizeof reads / sizeof *reads; r++) {
        const Read *read = &reads[r];
        printf("# plan %s:", read->name);
        char explain[256];
        (void)snprintf(explain, sizeof explain, "EXPLAIN QUERY PLAN %s", read->sql);
        sqlite3_stmt *plan = prepare(db, explain);
        while (sqlite3_step(plan) == SQLITE_ROW) printf(" %s;", sqlite3_column_text(plan, 3));
        sqlite3_finalize(plan);
        printf("\n");
        sqlite3_stmt *stmt = prepare(db, read->sql);
        for (unsigned trial = 0; trial < c->trials; trial++) {
            uint64_t state = (0x1D0000 + trial * 31 + strlen(read->name)) | 1;
            for (unsigned i = 0; i < read->ops; i++)
                operation(read->name, below(&state, c->rows), c->rows, &ops[i]);
            for (unsigned i = 0; i < read->ops; i++) {
                const Op *op = &ops[i];
                const uint64_t started = now_ns();
                if (op->email[0])
                    sqlite3_bind_text(stmt, 1, op->email, -1, SQLITE_STATIC);
                else
                    for (int p = 0; p < op->nparams; p++)
                        sqlite3_bind_int64(stmt, p + 1, op->params[p]);
                unsigned n = 0;
                int rc;
                while ((rc = sqlite3_step(stmt)) == SQLITE_ROW) {
                    if (n == 1024) die("too many rows", read->name);
                    got[n++] = (Pair){(uint64_t)sqlite3_column_int64(stmt, 0),
                                      (uint64_t)sqlite3_column_int64(stmt, 1)};
                }
                expect(db, rc, SQLITE_DONE, read->name);
                reset(db, stmt);
                qsort(got, n, sizeof *got, compare_pair);
                if (n != op->count || memcmp(got, op->expect, n * sizeof *got) != 0)
                    die("wrong rows", read->name);
                latencies[i] = now_ns() - started;
            }
            record(read->name, trial, read->ops, latencies);
            for (unsigned i = 0; i < read->ops; i++) free(ops[i].expect);
        }
        expect(db, sqlite3_finalize(stmt), SQLITE_OK, "finalize read");
    }
    free(ops);
    free(latencies);
    free(got);
}

static void run_writes(sqlite3 *db, const Config *c) {
    sqlite3_stmt *update = prepare(db, "UPDATE items SET score = ?2 WHERE id = ?1");
    uint64_t *latencies = malloc((c->update_ops + c->insert_batches + 1) * sizeof *latencies);
    if (!latencies) die("out of memory", NULL);
    uint64_t next_score = c->rows;
    for (unsigned trial = 0; trial < c->trials; trial++) {
        uint64_t state = (0x0B0000 + trial) | 1;
        for (unsigned i = 0; i < c->update_ops; i++) {
            const uint64_t id = below(&state, c->rows);
            const uint64_t started = now_ns();
            next_score++;
            sqlite3_bind_int64(update, 1, (int64_t)id);
            sqlite3_bind_int64(update, 2, (int64_t)next_score);
            expect(db, sqlite3_step(update), SQLITE_DONE, "update");
            reset(db, update);
            if (sqlite3_changes(db) != 1) die("update affected the wrong row count", NULL);
            latencies[i] = now_ns() - started;
        }
        record("update_indexed", trial, c->update_ops, latencies);
    }
    sqlite3_finalize(update);

    uint64_t next_id = c->rows * 2;
    const char *tables[] = {"items", "plain"}, *names[] = {"insert_indexed", "insert_plain"};
    for (int t = 0; t < 2; t++) {
        char sql[96];
        (void)snprintf(sql, sizeof sql, "INSERT INTO %s VALUES(?1, ?2, ?3, ?4, ?5)", tables[t]);
        sqlite3_stmt *insert = prepare(db, sql);
        uint64_t frames = 0, commits = 0;
        for (unsigned trial = 0; trial < c->trials; trial++) {
            for (unsigned b = 0; b < c->insert_batches; b++) {
                const uint64_t started = now_ns();
                execute(db, "BEGIN");
                for (unsigned k = 0; k < INSERT_BATCH; k++) {
                    const uint64_t id = next_id++;
                    char email[32];
                    email_of(id, email);
                    sqlite3_bind_int64(insert, 1, (int64_t)id);
                    sqlite3_bind_text(insert, 2, email, -1, SQLITE_TRANSIENT);
                    sqlite3_bind_int64(insert, 3, (int64_t)grp_of(id));
                    sqlite3_bind_int64(insert, 4, (int64_t)id);
                    sqlite3_bind_text(insert, 5, NOTE, -1, SQLITE_TRANSIENT);
                    expect(db, sqlite3_step(insert), SQLITE_DONE, "insert");
                    reset(db, insert);
                }
                execute(db, "COMMIT");
                latencies[b] = (now_ns() - started) / INSERT_BATCH;
                frames += (uint64_t)wal_frames_commit;
                commits++;
            }
            record(names[t], trial, c->insert_batches, latencies);
        }
        printf("# wal_frames_per_commit %s=%.1f wal_bytes_per_commit %s=%.0f\n", names[t],
               (double)frames / (double)commits, names[t],
               (double)frames * (24.0 + 8192.0) / (double)commits);
        sqlite3_finalize(insert);
    }
    free(latencies);
}

static unsigned parse_unsigned(const char *flag, const char *text) {
    char *end = NULL;
    const unsigned long value = text ? strtoul(text, &end, 10) : 0;
    if (!text || *end || value == 0 || value > 100000000ul) die("bad value for", flag);
    return (unsigned)value;
}

int main(int argc, char **argv) {
    Config c = {100000, 3, 10000, 200, 5, 16};
    for (int i = 1; i < argc; i += 2) {
        const char *flag = argv[i], *value = i + 1 < argc ? argv[i + 1] : NULL;
        if (strcmp(flag, "--rows") == 0) c.rows = parse_unsigned(flag, value);
        else if (strcmp(flag, "--trials") == 0) c.trials = parse_unsigned(flag, value);
        else if (strcmp(flag, "--ops") == 0) c.ops = parse_unsigned(flag, value);
        else if (strcmp(flag, "--update-ops") == 0) c.update_ops = parse_unsigned(flag, value);
        else if (strcmp(flag, "--insert-batches") == 0) c.insert_batches = parse_unsigned(flag, value);
        else if (strcmp(flag, "--cache-mib") == 0) c.cache_mib = parse_unsigned(flag, value);
        else if (strcmp(flag, "--checkpoint-frames") == 0)
            checkpoint_frames = (int)parse_unsigned(flag, value);
        else die("unknown or incomplete flag", flag);
    }
    if (c.rows < 10000 || c.rows % 16 || c.rows % 7919 == 0)
        die("--rows must be at least 10000, a multiple of 16, coprime with 7919", NULL);
    if (c.trials > MAX_TRIALS) die("--trials must be at most 64", NULL);
    groups = c.rows / 16;
    inverse = modular_inverse(7919, (int64_t)c.rows);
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

    char scratch[MAX_PATH], db_path[MAX_PATH + 32], file[MAX_PATH + 48];
    const int n = snprintf(scratch, sizeof scratch, "%s" PATH_SEP "sqlite-idxbench-%lu-%llu", work_dir,
                           pid, (unsigned long long)now_ns());
    if (n < 0 || n >= MAX_PATH - 32) die("PINBENCH_WORK_DIR is too long", work_dir);
#ifdef _WIN32
    if (!CreateDirectoryA(scratch, NULL)) die("cannot create scratch directory", scratch);
#else
    if (mkdir(scratch, 0700)) die("cannot create scratch directory", scratch);
#endif
    (void)snprintf(db_path, sizeof db_path, "%s" PATH_SEP "fixture.db", scratch);

    const uint64_t load_started = now_ns();
    sqlite3 *db = open_fixture(db_path, c.rows, c.cache_mib);
    printf("# sqlite-idxbench (SQLite counterpart of idxbench)\n");
    printf("# sqlite=%s journal_mode=wal synchronous=full page_size=8192 cache_mib=%d\n",
           sqlite3_libversion(), c.cache_mib);
    printf("# checkpoint_frames=%d\n", checkpoint_frames);
    printf("# rows=%" PRIu64 " trials=%u ops=%u update_ops=%u insert_batches=%ux%d\n", c.rows,
           c.trials, c.ops, c.update_ops, c.insert_batches, INSERT_BATCH);
    printf("# load_s=%.1f\n", (double)(now_ns() - load_started) / 1e9);
    {
        sqlite3_stmt *pages = prepare(db, "PRAGMA page_count");
        expect(db, sqlite3_step(pages), SQLITE_ROW, "page_count");
        printf("# footprint_pages=%lld footprint_bytes=%lld\n", sqlite3_column_int64(pages, 0),
               sqlite3_column_int64(pages, 0) * 8192);
        sqlite3_finalize(pages);
    }
    fprintf(stderr, "trial,workload,path,index,ops,ns_per_op,p50_ns,p99_ns\n");
    run_reads(db, &c);
    printf("workload,path,rows,ops,ns_per_op,p50_ns,p99_ns\n");
    run_writes(db, &c);
    expect(db, sqlite3_close(db), SQLITE_OK, "close");
    const char *suffixes[] = {"", "-wal", "-shm"};
    for (int i = 0; i < 3; i++) {
        (void)snprintf(file, sizeof file, "%s%s", db_path, suffixes[i]);
        remove(file);
    }
#ifdef _WIN32
    RemoveDirectoryA(scratch);
#else
    rmdir(scratch);
#endif
    for (unsigned i = 0; i < result_count; i++) print_median(&results[i], c.rows);
    return 0;
}
