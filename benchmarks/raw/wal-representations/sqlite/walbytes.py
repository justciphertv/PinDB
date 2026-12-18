"""SQLite WAL bytes per commit for the walproto workloads (journal_mode=WAL, synchronous=FULL,
page_size=8192, autocheckpoint off). Frame = 24-byte header + page."""
import os, random, sqlite3, sys, time
work = sys.argv[1]
rows = int(sys.argv[2]) if len(sys.argv) > 2 else 100000
commits = 40
print(f"# sqlite {sqlite3.sqlite_version} rows={rows} commits={commits}")
print("workload,rows,commits,wal_bytes_per_commit,frames_per_commit,pages_in_db")
def open_db(name):
    path = os.path.join(work, name + ".db")
    for suffix in ("", "-wal", "-shm"):
        if os.path.exists(path + suffix):
            os.remove(path + suffix)
    db = sqlite3.connect(path, isolation_level=None)
    db.execute("PRAGMA page_size=8192")
    db.execute("PRAGMA journal_mode=WAL")
    db.execute("PRAGMA synchronous=FULL")
    db.execute("PRAGMA wal_autocheckpoint=0")
    db.execute("PRAGMA cache_size=-16384")
    return db, path
def measure(name, db, path, body):
    db.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    before = os.path.getsize(path + "-wal")
    for c in range(commits):
        db.execute("BEGIN")
        body(c)
        db.execute("COMMIT")
    after = os.path.getsize(path + "-wal")
    per = (after - before) / commits
    pages = db.execute("PRAGMA page_count").fetchone()[0]
    print(f"{name},{rows},{commits},{per:.0f},{per / (24 + 8192):.1f},{pages}")
    db.close()
rng = random.Random(1)
def raw(name, body):
    db, path = open_db(name)
    db.execute("CREATE TABLE kv (k BLOB PRIMARY KEY, v BLOB) WITHOUT ROWID")
    for start in range(0, rows, 1000):
        db.execute("BEGIN")
        db.executemany("INSERT INTO kv VALUES (?, ?)", (((r * 2).to_bytes(8, "big"), bytes([7]) * 80) for r in range(start, min(start + 1000, rows))))
        db.execute("COMMIT")
    measure(name, db, path, lambda c: body(db, c))
state = {"next": rows * 2}
def seq(db, c):
    for _ in range(512):
        db.execute("INSERT INTO kv VALUES (?, ?)", (state["next"].to_bytes(8, "big"), bytes([7]) * 80)); state["next"] += 2
def scat(n):
    def body(db, c):
        for _ in range(n):
            db.execute("INSERT OR REPLACE INTO kv VALUES (?, ?)", ((rng.randrange(rows) * 2 + 1).to_bytes(8, "big"), bytes([7]) * 80))
    return body
def upd_small(db, c):
    for _ in range(512):
        db.execute("UPDATE kv SET v = ? WHERE k = ?", ((c + 1).to_bytes(8, "little") + bytes([7]) * 72, (rng.randrange(rows) * 2).to_bytes(8, "big")))
def del512(db, c):
    for _ in range(512):
        db.execute("DELETE FROM kv WHERE k = ?", ((rng.randrange(rows) * 2).to_bytes(8, "big"),))
raw("seq512", seq); state["next"] = rows * 2
raw("scat128", scat(128)); raw("scat512", scat(512)); raw("upd_small", upd_small); raw("del512", del512)
def sql(name, indexed):
    db, path = open_db(name)
    db.execute("CREATE TABLE t (id INTEGER PRIMARY KEY, email TEXT NOT NULL, grp INTEGER NOT NULL, score INTEGER NOT NULL, note TEXT NOT NULL)")
    if indexed:
        db.execute("CREATE UNIQUE INDEX by_email ON t (email)")
        db.execute("CREATE INDEX by_grp_score ON t (grp, score)")
        db.execute("CREATE INDEX by_score ON t (score)")
    row = lambda i, s: (i, f"u{i:08}@x.test", i % 1000, s, "indexed-fixture-row-note")
    for start in range(0, rows, 800):
        db.execute("BEGIN")
        db.executemany("INSERT INTO t VALUES (?,?,?,?,?)", (row(r, r * 7919 % rows) for r in range(start, min(start + 800, rows))))
        db.execute("COMMIT")
    nxt = {"id": rows * 2}
    def body(c):
        for _ in range(500):
            i = nxt["id"]; nxt["id"] += 1
            db.execute("INSERT INTO t VALUES (?,?,?,?,?)", row(i, i))
    measure(name, db, path, body)
sql("sql_indexed", True); sql("sql_plain", False)
