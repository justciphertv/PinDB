// SPDX-License-Identifier: MPL-2.0
// Copyright 2026 Hive Foundry LLC

#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#ifdef PINBENCH_STANDALONE_SQLITE
#include <sqlite3.h>
#else
#include <winsqlite/winsqlite3.h>
#endif
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static int owned_results;
static unsigned rows = 16384;

enum { UPDATES = 104, TRIALS = 7, KEY_BYTES = 4, VALUE_BYTES = 64 };
typedef unsigned char Key[KEY_BYTES];
typedef unsigned char Value[VALUE_BYTES];

static void expect(sqlite3 *db, int actual, int wanted, const char *operation) {
    if (actual != wanted) {
        fprintf(stderr, "%s: got %d, expected %d (%s)\n",
                operation, actual, wanted, db ? sqlite3_errmsg(db) : "database unavailable");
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

static void run(sqlite3 *db, sqlite3_stmt *stmt) {
    expect(db, sqlite3_step(stmt), SQLITE_DONE, "step");
    expect(db, sqlite3_reset(stmt), SQLITE_OK, "reset");
}

static void finish(sqlite3 *db, sqlite3_stmt *stmt) {
    expect(db, sqlite3_finalize(stmt), SQLITE_OK, "finalize");
}

static void check_setting(sqlite3 *db, const char *pragma, const char *wanted) {
    sqlite3_stmt *stmt = prepare(db, pragma);
    expect(db, sqlite3_step(stmt), SQLITE_ROW, pragma);
    const unsigned char *result = sqlite3_column_text(stmt, 0);
    if (!result || strcmp((const char *)result, wanted) != 0) {
        fprintf(stderr, "%s: wanted %s, got %s\n", pragma, wanted, result ? (const char *)result : "(null)");
        exit(1);
    }
    finish(db, stmt);
}

static sqlite3 *open_db(const char *path, int create) {
    sqlite3 *db = NULL;
    int flags = SQLITE_OPEN_READWRITE | SQLITE_OPEN_FULLMUTEX | (create ? SQLITE_OPEN_CREATE : 0);
    const int rc = sqlite3_open_v2(path, &db, flags, NULL);
    expect(db, rc, SQLITE_OK, "open");
    expect(db, sqlite3_db_config(db, SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, 1, NULL),
           SQLITE_OK, "disable checkpoint on close");
    expect(db, sqlite3_busy_timeout(db, 5000), SQLITE_OK, "set busy timeout");
    if (create) execute(db, "PRAGMA page_size=8192");
    check_setting(db, create ? "PRAGMA journal_mode=WAL" : "PRAGMA journal_mode", "wal");
    execute(db, "PRAGMA synchronous=FULL");
    check_setting(db, "PRAGMA synchronous", "2");
    check_setting(db, "PRAGMA page_size", "8192");
    char configured_cache[24];
    const DWORD cache_chars = GetEnvironmentVariableA("PINBENCH_SQLITE_CACHE_KIB", configured_cache, sizeof(configured_cache));
    if (cache_chars) {
        char *end = NULL;
        if (cache_chars >= sizeof(configured_cache)) exit(2);
        const unsigned long kib = strtoul(configured_cache, &end, 10);
        if (!kib || kib > 524288 || !end || *end) exit(2);
        char assignment[80];
        char expected[24];
        (void)snprintf(assignment, sizeof(assignment), "PRAGMA cache_size=-%lu", kib);
        (void)snprintf(expected, sizeof(expected), "-%lu", kib);
        execute(db, assignment);
        check_setting(db, "PRAGMA cache_size", expected);
    }
    expect(db, sqlite3_wal_autocheckpoint(db, 0), SQLITE_OK, "disable automatic checkpoints");
    return db;
}

static void checkpoint(sqlite3 *db) {
    expect(db, sqlite3_wal_checkpoint_v2(db, "main", SQLITE_CHECKPOINT_TRUNCATE, NULL, NULL),
           SQLITE_OK, "truncate checkpoint");
}

static void row_key(unsigned row, Key key) {
    const unsigned encoded = row * 2;
    for (unsigned index = 0; index < KEY_BYTES; index++) {
        key[index] = (unsigned char)(encoded >> ((KEY_BYTES - 1 - index) * 8));
    }
}

static void row_value(const Key key, Value value) {
    memset(value, 0x5A, VALUE_BYTES);
    memcpy(value, key, KEY_BYTES);
}

static void set_row(sqlite3 *db, sqlite3_stmt *stmt, const Key key, const Value value) {
    expect(db, sqlite3_bind_blob(stmt, 1, key, KEY_BYTES, SQLITE_STATIC), SQLITE_OK, "bind key");
    expect(db, sqlite3_bind_blob(stmt, 2, value, VALUE_BYTES, SQLITE_STATIC), SQLITE_OK, "bind value");
    run(db, stmt);
    if (sqlite3_changes(db) != 1) {
        fprintf(stderr, "write modified a different number of rows\n");
        exit(1);
    }
    expect(db, sqlite3_clear_bindings(stmt), SQLITE_OK, "clear write bindings");
}

static void verify_value(sqlite3_stmt *stmt, int column, const Value wanted) {
    const void *value = sqlite3_column_blob(stmt, column);
    if (sqlite3_column_bytes(stmt, column) != VALUE_BYTES || !value ||
        memcmp(value, wanted, VALUE_BYTES) != 0) {
        fprintf(stderr, "value differs from fixture\n");
        exit(1);
    }
}

static void seed(sqlite3 *db) {
    execute(db, "CREATE TABLE storage (k BLOB PRIMARY KEY, v BLOB NOT NULL) WITHOUT ROWID");
    sqlite3_stmt *insert = prepare(db, "INSERT INTO storage VALUES (?1, ?2)");
    const unsigned batch_rows = rows > 1000000 ? 32768 : (rows > 16384 ? 8192 : 256);
    for (unsigned first = 0; first < rows; first += batch_rows) {
        const unsigned end = rows - first < batch_rows ? rows : first + batch_rows;
        execute(db, "BEGIN IMMEDIATE");
        for (unsigned row = first; row < end; row++) {
            Key key;
            Value value;
            row_key(row, key);
            row_value(key, value);
            set_row(db, insert, key, value);
        }
        execute(db, "COMMIT");
    }
    finish(db, insert);
    sqlite3_stmt *scan = prepare(db, "SELECT k, v FROM storage ORDER BY k");
    for (unsigned row = 0; row < rows; row++) {
        Key key;
        Value value;
        row_key(row, key);
        row_value(key, value);
        expect(db, sqlite3_step(scan), SQLITE_ROW, "verify seed");
        const void *found = sqlite3_column_blob(scan, 0);
        if (sqlite3_column_bytes(scan, 0) != KEY_BYTES || !found || memcmp(found, key, KEY_BYTES) != 0) {
            fprintf(stderr, "key differs from fixture\n");
            exit(1);
        }
        verify_value(scan, 1, value);
    }
    expect(db, sqlite3_step(scan), SQLITE_DONE, "verify seed extent");
    finish(db, scan);
    checkpoint(db);
}

static int compare_u64(const void *left, const void *right) {
    const uint64_t l = *(const uint64_t *)left;
    const uint64_t r = *(const uint64_t *)right;
    return (l > r) - (l < r);
}

static LONGLONG now(void) {
    LARGE_INTEGER counter;
    if (!QueryPerformanceCounter(&counter)) exit(1);
    return counter.QuadPart;
}

static uint64_t ns(LONGLONG ticks, LONGLONG frequency) {
    return (uint64_t)((double)ticks * 1e9 / (double)frequency);
}

enum { POINT_COUNT = 20000, SCANS = 2000, SCAN_WIDTH = 32 };
static volatile unsigned observed;

static unsigned draw(uint64_t *seed, unsigned limit) {
    *seed = *seed * UINT64_C(6364136223846793005) + 1;
    return (unsigned)(*seed >> 32) % limit;
}

static void bind_key(sqlite3 *db, sqlite3_stmt *stmt, int slot, const Key key) {
    expect(db, sqlite3_bind_blob(stmt, slot, key, KEY_BYTES, SQLITE_STATIC), SQLITE_OK, "bind key");
}

static void consume(sqlite3_stmt *stmt, int column, int size) {
    const unsigned char *bytes = sqlite3_column_blob(stmt, column);
    if (!bytes || sqlite3_column_bytes(stmt, column) != size) exit(1);
    unsigned char *copy = NULL;
    if (owned_results) {
        static void *(*volatile copy_bytes)(void *, const void *, size_t) = memcpy;
        copy = malloc((size_t)size);
        if (!copy) exit(1);
        copy_bytes(copy, bytes, (size_t)size);
        bytes = copy;
    }
    observed += bytes[0] + bytes[size - 1];
    free(copy);
}

static void point(sqlite3 *db, sqlite3_stmt *stmt, const Key key, int hit) {
    bind_key(db, stmt, 1, key);
    expect(db, sqlite3_step(stmt), hit ? SQLITE_ROW : SQLITE_DONE, "point query");
    if (hit) consume(stmt, 0, VALUE_BYTES);
    expect(db, sqlite3_reset(stmt), SQLITE_OK, "reset point query");
}

static void range(sqlite3 *db, sqlite3_stmt *stmt, const Key keys[2]) {
    bind_key(db, stmt, 1, keys[0]);
    bind_key(db, stmt, 2, keys[1]);
    for (unsigned row = 0; row < SCAN_WIDTH; row++) {
        expect(db, sqlite3_step(stmt), SQLITE_ROW, "range row");
        consume(stmt, 0, KEY_BYTES);
        consume(stmt, 1, VALUE_BYTES);
    }
    expect(db, sqlite3_step(stmt), SQLITE_DONE, "range end");
    expect(db, sqlite3_reset(stmt), SQLITE_OK, "reset range query");
}

static void print_trial(const char *workload, unsigned trial, uint64_t *durations,
                        unsigned operations, uint64_t elapsed) {
    qsort(durations, operations, sizeof(durations[0]), compare_u64);
    printf("sqlite,%s,%u,%u,%llu,%llu,%llu,%llu,%llu,%llu\n", workload, trial, operations,
           (unsigned long long)elapsed,
           (unsigned long long)durations[(operations * 50 + 99) / 100 - 1],
           (unsigned long long)durations[(operations * 95 + 99) / 100 - 1],
           (unsigned long long)durations[(operations * 99 + 99) / 100 - 1],
           (unsigned long long)durations[(operations * 999 + 999) / 1000 - 1],
           (unsigned long long)durations[operations - 1]);
}

static void read_trials(sqlite3 *db, LONGLONG frequency, int transactional) {
    static Key point_keys[POINT_COUNT];
    static Key scan_keys[SCANS][2];
    static uint64_t durations[POINT_COUNT];
    uint64_t seed_value = 91731;
    for (unsigned i = 0; i < POINT_COUNT; i++) {
        row_key(draw(&seed_value, rows), point_keys[i]);
        point_keys[i][KEY_BYTES - 1] |= (unsigned char)(i % 2);
    }
    for (unsigned i = 0; i < SCANS; i++) {
        const unsigned start = draw(&seed_value, rows - SCAN_WIDTH + 1);
        row_key(start, scan_keys[i][0]);
        row_key(start + SCAN_WIDTH, scan_keys[i][1]);
    }
    sqlite3_stmt *get = prepare(db, "SELECT v FROM storage WHERE k = ?1");
    sqlite3_stmt *scan = prepare(db, "SELECT k, v FROM storage WHERE k >= ?1 AND k < ?2 ORDER BY k");
    for (unsigned i = 0; i < POINT_COUNT; i++) point(db, get, point_keys[i], i % 2 == 0);
    for (unsigned i = 0; i < SCANS; i++) range(db, scan, scan_keys[i]);
    puts("backend,workload,trial,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,p999_ns,max_ns");
    sqlite3_stmt *begin = transactional ? prepare(db, "BEGIN") : NULL;
    sqlite3_stmt *commit = transactional ? prepare(db, "COMMIT") : NULL;
    for (unsigned trial = 1; trial <= TRIALS; trial++) {
        if (transactional) {
            run(db, begin);
            point(db, get, point_keys[0], 1);
        }
        LONGLONG start = now();
        for (unsigned i = 0; i < POINT_COUNT; i++) {
            const LONGLONG one = now();
            point(db, get, point_keys[i], i % 2 == 0);
            durations[i] = ns(now() - one, frequency);
        }
        print_trial("point_mixed", trial, durations, POINT_COUNT, ns(now() - start, frequency));
        start = now();
        for (unsigned i = 0; i < SCANS; i++) {
            const LONGLONG one = now();
            range(db, scan, scan_keys[i]);
            durations[i] = ns(now() - one, frequency);
        }
        print_trial("range_32", trial, durations, SCANS, ns(now() - start, frequency));
        if (transactional) {
            run(db, commit);
            start = now();
            for (unsigned i = 0; i < POINT_COUNT; i++) {
                const LONGLONG one = now();
                run(db, begin);
                /* A deferred BEGIN takes its snapshot at first read. */
                point(db, get, point_keys[0], 1);
                run(db, commit);
                durations[i] = ns(now() - one, frequency);
            }
            print_trial("snapshot_acquire_touch_release", trial, durations, POINT_COUNT,
                        ns(now() - start, frequency));
        }
    }
    if (transactional) {
        finish(db, begin);
        finish(db, commit);
    }
    finish(db, get);
    finish(db, scan);
}

static void storage(const char *phase, const char *path) {
    const char *suffixes[] = {"", "-wal", "-shm"};
    printf("%s", phase);
    for (unsigned index = 0; index < 3; index++) {
        char name[1024];
        (void)snprintf(name, sizeof(name), "%s%s", path, suffixes[index]);
        WIN32_FILE_ATTRIBUTE_DATA file;
        unsigned long long bytes = 0;
        if (GetFileAttributesExA(name, GetFileExInfoStandard, &file)) {
            bytes = ((unsigned long long)file.nFileSizeHigh << 32) | file.nFileSizeLow;
        } else if (GetLastError() != ERROR_FILE_NOT_FOUND) {
            exit(1);
        }
        printf(",%llu", bytes);
    }
    puts("");
}

static void resource_workload(sqlite3 *db, const char *path) {
    puts("phase,db_bytes,wal_bytes,shm_bytes");
    storage("seed_checkpoint", path);
    sqlite3_stmt *update = prepare(db, "UPDATE storage SET v = ?2 WHERE k = ?1");
    for (unsigned index = 0; index < UPDATES; index++) {
        Key key;
        Value value;
        row_key(index * rows / UPDATES, key);
        row_value(key, value);
        value[VALUE_BYTES - 1] = 1;
        execute(db, "BEGIN IMMEDIATE");
        set_row(db, update, key, value);
        execute(db, "COMMIT");
    }
    finish(db, update);
    storage("104_commits", path);
    checkpoint(db);
    storage("after_checkpoint", path);
}

typedef struct {
    sqlite3 *db;
    CRITICAL_SECTION mutex;
    CONDITION_VARIABLE wake;
    unsigned issued;
    unsigned serving;
} WriterQueue;

typedef struct {
    const char *path;
    unsigned first;
    unsigned count;
    unsigned marker;
    LONGLONG frequency;
    HANDLE ready;
    HANDLE start;
    HANDLE done;
    uint64_t *durations;
    WriterQueue *queue;
} Work;

static void check_win(BOOL success, const char *operation) {
    if (!success) {
        fprintf(stderr, "%s failed (%lu)\n", operation, (unsigned long)GetLastError());
        exit(1);
    }
}

static void wait_one(HANDLE signal) {
    check_win(WaitForSingleObject(signal, INFINITE) == WAIT_OBJECT_0, "wait");
}

static void update_row(unsigned index, unsigned marker, Key key, Value value) {
    row_key(index * rows / UPDATES, key);
    row_value(key, value);
    value[VALUE_BYTES - 1] = (unsigned char)marker;
}

static void enter_queue(WriterQueue *queue) {
    if (!queue) return;
    EnterCriticalSection(&queue->mutex);
    const unsigned ticket = queue->issued++;
    while (queue->serving != ticket) {
        check_win(SleepConditionVariableCS(&queue->wake, &queue->mutex, INFINITE), "wait for writer");
    }
    LeaveCriticalSection(&queue->mutex);
}

static void leave_queue(WriterQueue *queue) {
    if (!queue) return;
    EnterCriticalSection(&queue->mutex);
    queue->serving++;
    WakeAllConditionVariable(&queue->wake);
    LeaveCriticalSection(&queue->mutex);
}

static DWORD WINAPI producer(void *argument) {
    Work *work = (Work *)argument;
    sqlite3 *db = work->queue ? work->queue->db : open_db(work->path, 0);
    sqlite3_stmt *begin = prepare(db, "BEGIN IMMEDIATE");
    sqlite3_stmt *update = prepare(db, "UPDATE storage SET v = ?2 WHERE k = ?1");
    sqlite3_stmt *commit = prepare(db, "COMMIT");
    Key keys[UPDATES];
    Value values[UPDATES];
    for (unsigned index = 0; index < work->count; index++) {
        update_row(index + work->first, work->marker, keys[index], values[index]);
    }
    check_win(ReleaseSemaphore(work->ready, 1, NULL), "ready");
    wait_one(work->start);
    for (unsigned index = 0; index < work->count; index++) {
        const LONGLONG started = now();
        enter_queue(work->queue);
        run(db, begin);
        set_row(db, update, keys[index], values[index]);
        run(db, commit);
        leave_queue(work->queue);
        work->durations[index] = ns(now() - started, work->frequency);
    }
    check_win(ReleaseSemaphore(work->done, 1, NULL), "done");
    finish(db, begin);
    finish(db, update);
    finish(db, commit);
    if (!work->queue) expect(db, sqlite3_close(db), SQLITE_OK, "close before verification");
    return 0;
}

static void verify_after_reopen(const char *path, unsigned marker) {
    sqlite3 *db = open_db(path, 0);
    sqlite3_stmt *lookup = prepare(db, "SELECT v FROM storage WHERE k = ?1");
    for (unsigned index = 0; index < UPDATES; index++) {
        Key key;
        Value value;
        update_row(index, marker, key, value);
        expect(db, sqlite3_bind_blob(lookup, 1, key, KEY_BYTES, SQLITE_STATIC),
            SQLITE_OK, "bind verification key");
        expect(db, sqlite3_step(lookup), SQLITE_ROW, "verify reopened value");
        verify_value(lookup, 0, value);
        expect(db, sqlite3_reset(lookup), SQLITE_OK, "reset lookup");
        expect(db, sqlite3_clear_bindings(lookup), SQLITE_OK, "clear lookup");
    }
    finish(db, lookup);
    char count[32];
    (void)snprintf(count, sizeof(count), "%u", rows);
    check_setting(db, "SELECT count(*) FROM storage", count);
    checkpoint(db);
    expect(db, sqlite3_close(db), SQLITE_OK, "close after checkpoint");
}

static void bench(const char *path, unsigned trial, unsigned writers,
                  unsigned marker, LONGLONG frequency, int managed) {
    HANDLE ready = CreateSemaphoreW(NULL, 0, (LONG)writers, NULL);
    HANDLE done = CreateSemaphoreW(NULL, 0, (LONG)writers, NULL);
    HANDLE start = CreateEventW(NULL, TRUE, FALSE, NULL);
    check_win(ready && done && start, "create benchmark signals");

    WriterQueue queue = {0};
    if (managed) {
        queue.db = open_db(path, 0);
        InitializeCriticalSection(&queue.mutex);
        InitializeConditionVariable(&queue.wake);
    }

    Work work[8];
    HANDLE threads[8];
    uint64_t durations[UPDATES];
    const unsigned count = UPDATES / writers;
    for (unsigned index = 0; index < writers; index++) {
        work[index] = (Work) {
            path, index * count, count, marker, frequency, ready, start, done, durations + index * count, managed ? &queue : NULL
        };
        threads[index] = CreateThread(NULL, 0, producer, &work[index], 0, NULL);
        check_win(threads[index] != NULL, "create producer");
    }
    for (unsigned index = 0; index < writers; index++) wait_one(ready);
    const LONGLONG started = now();
    check_win(SetEvent(start), "start benchmark");
    for (unsigned index = 0; index < writers; index++) wait_one(done);
    const uint64_t elapsed = ns(now() - started, frequency);
    for (unsigned index = 0; index < writers; index++) {
        wait_one(threads[index]);
        CloseHandle(threads[index]);
    }
    CloseHandle(ready);
    CloseHandle(done);
    CloseHandle(start);

    if (managed) {
        expect(queue.db, sqlite3_close(queue.db), SQLITE_OK, "close managed connection");
        DeleteCriticalSection(&queue.mutex);
    }
    verify_after_reopen(path, marker);
    char workload[32];
    (void)snprintf(workload, sizeof(workload), "writers_%u", writers);
    print_trial(workload, trial, durations, UPDATES, elapsed);
}

static void concurrent_workload(const char *path, LONGLONG frequency, int managed) {
    const unsigned widths[] = {1, 2, 8};
    puts("backend,workload,trial,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,p999_ns,max_ns");
    for (unsigned trial = 1; trial <= TRIALS; trial++) {
        for (unsigned offset = 0; offset < 3; offset++) {
            bench(path, trial, widths[(trial - 1 + offset) % 3],
                  (trial - 1) * 3 + offset + 1, frequency, managed);
        }
    }
}
static void relational_workload(sqlite3 *db, const char *path, LONGLONG frequency) {
    static uint64_t durations[POINT_COUNT];
    static unsigned points[POINT_COUNT];
    static unsigned ranges[SCANS];
    uint64_t random = 91731;
    for (unsigned i = 0; i < POINT_COUNT; i++) points[i] = 2 * draw(&random, rows) + i % 2;
    for (unsigned i = 0; i < SCANS; i++) ranges[i] = 2 * draw(&random, rows - SCAN_WIDTH + 1);
    execute(db, "CREATE TABLE accounts(id INTEGER PRIMARY KEY,owner TEXT NOT NULL,"
                "balance_cents INTEGER NOT NULL,status INTEGER NOT NULL) STRICT");
    sqlite3_stmt *insert = prepare(db, "INSERT INTO accounts VALUES(?1,'account-holder-0',10000,1)");
    for (unsigned i = 0; i < rows; i++) {
        if (i % 1024 == 0) execute(db, "BEGIN IMMEDIATE");
        expect(db, sqlite3_bind_int64(insert, 1, 2 * (sqlite3_int64)i), SQLITE_OK, "seed id");
        run(db, insert);
        if (i % 1024 == 1023 || i + 1 == rows) execute(db, "COMMIT");
        if (i % 32768 == 32767) checkpoint(db);
    }
    finish(db, insert);
    LONGLONG began = now();
    checkpoint(db);
    WIN32_FILE_ATTRIBUTE_DATA file;
    if (!GetFileAttributesExA(path, GetFileExInfoStandard, &file)) exit(1);
    fprintf(stderr, "fixture,%u,%llu,%llu\n", rows,
            ((unsigned long long)file.nFileSizeHigh << 32) | file.nFileSizeLow,
            (unsigned long long)ns(now() - began, frequency));

    sqlite3_stmt *verify = prepare(db, "SELECT id,owner FROM accounts ORDER BY id");
    for (unsigned i = 0; i < rows; i++) {
        expect(db, sqlite3_step(verify), SQLITE_ROW, "verify row");
        assert(sqlite3_column_int64(verify, 0) == 2 * (sqlite3_int64)i);
        assert(strcmp((const char *)sqlite3_column_text(verify, 1), "account-holder-0") == 0);
    }
    expect(db, sqlite3_step(verify), SQLITE_DONE, "verify fixture end");
    finish(db, verify);

    sqlite3_stmt *point_stmt = prepare(db, "SELECT owner FROM accounts WHERE id=?1");
    sqlite3_stmt *range_stmt = prepare(db, "SELECT owner FROM accounts WHERE id>=?1 AND id<?2 ORDER BY id");
    sqlite3_stmt *update = prepare(db, "UPDATE accounts SET balance_cents=?2 WHERE id=?1");
    const unsigned updates = 100;
    const unsigned trials = rows >= 1000000 ? 3 : TRIALS;
    puts("backend,workload,trial,operations,elapsed_ns,p50_ns,p95_ns,p99_ns,p999_ns,max_ns");
    for (unsigned trial = 1; trial <= trials; trial++) {
        execute(db, "BEGIN");
        began = now();
        for (unsigned i = 0; i < POINT_COUNT; i++) {
            const LONGLONG op = now();
            expect(db, sqlite3_bind_int64(point_stmt, 1, points[i]), SQLITE_OK, "bind id");
            const int rc = sqlite3_step(point_stmt);
            expect(db, rc, points[i] % 2 ? SQLITE_DONE : SQLITE_ROW, "point result");
            if (rc == SQLITE_ROW) observed += sqlite3_column_text(point_stmt, 0)[0];
            expect(db, sqlite3_reset(point_stmt), SQLITE_OK, "reset point");
            durations[i] = ns(now() - op, frequency);
        }
        print_trial("typed_projection", trial, durations, POINT_COUNT, ns(now() - began, frequency));
        began = now();
        for (unsigned i = 0; i < SCANS; i++) {
            const LONGLONG op = now();
            expect(db, sqlite3_bind_int64(range_stmt, 1, ranges[i]), SQLITE_OK, "range start");
            expect(db, sqlite3_bind_int64(range_stmt, 2, ranges[i] + 2 * SCAN_WIDTH), SQLITE_OK, "range end");
            for (unsigned j = 0; j < SCAN_WIDTH; j++) {
                expect(db, sqlite3_step(range_stmt), SQLITE_ROW, "range result");
                observed += sqlite3_column_text(range_stmt, 0)[0];
            }
            expect(db, sqlite3_step(range_stmt), SQLITE_DONE, "range end");
            expect(db, sqlite3_reset(range_stmt), SQLITE_OK, "reset range");
            durations[i] = ns(now() - op, frequency);
        }
        print_trial("range_projection", trial, durations, SCANS, ns(now() - began, frequency));
        execute(db, "COMMIT");
    }
    for (unsigned trial = 1; trial <= trials; trial++) {
        began = now();
        for (unsigned i = 0; i < updates; i++) {
            const LONGLONG op = now();
            execute(db, "BEGIN IMMEDIATE");
            expect(db, sqlite3_bind_int64(update, 1, 2 * (sqlite3_int64)i), SQLITE_OK, "update id");
            expect(db, sqlite3_bind_int(update, 2, 10000 + (int)trial), SQLITE_OK, "update balance");
            run(db, update);
            execute(db, "COMMIT");
            durations[i] = ns(now() - op, frequency);
        }
        print_trial("durable_update", trial, durations, updates, ns(now() - began, frequency));
    }
    finish(db, point_stmt);
    finish(db, range_stmt);
    finish(db, update);
}


int main(int argc, char **argv) {
    if (argc != 3 && argc != 4) return 2;
    if (argc == 4) {
        char *end = NULL;
        const unsigned long requested = strtoul(argv[3], &end, 10);
        if (!end || *end || requested < UPDATES || requested > 100000000UL) return 2;
        rows = (unsigned)requested;
    }
    LARGE_INTEGER frequency;
    if (!QueryPerformanceFrequency(&frequency)) return 1;
    fprintf(stderr, "SQLite %s, %s\n", sqlite3_libversion(), sqlite3_sourceid());
    sqlite3 *db = open_db(argv[2], 1);
    if (strcmp(argv[1], "--relational") == 0) {
        relational_workload(db, argv[2], frequency.QuadPart);
        expect(db, sqlite3_close(db), SQLITE_OK, "close relational fixture");
        return 0;
    }
    seed(db);
    const int snapshot = strcmp(argv[1], "--snapshot-reads") == 0;
    if (snapshot || strcmp(argv[1], "--reads") == 0 || strcmp(argv[1], "--reads-owned") == 0) {
        owned_results = strcmp(argv[1], "--reads-owned") == 0;
        read_trials(db, frequency.QuadPart, snapshot);
    }
    else if (strcmp(argv[1], "--writers") == 0 || strcmp(argv[1], "--writer-queue") == 0) {
        expect(db, sqlite3_close(db), SQLITE_OK, "close seeded fixture");
        concurrent_workload(argv[2], frequency.QuadPart, strcmp(argv[1], "--writer-queue") == 0);
        return 0;
    }
    else if (strcmp(argv[1], "--resources") == 0) resource_workload(db, argv[2]);
    else return 2;
    expect(db, sqlite3_close(db), SQLITE_OK, "close");
    return 0;
}
