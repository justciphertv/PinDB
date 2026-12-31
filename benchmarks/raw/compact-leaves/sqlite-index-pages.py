import sqlite3,sys
n=1000000; c=sqlite3.connect(sys.argv[1]); c.execute("PRAGMA page_size=8192"); c.execute("PRAGMA journal_mode=WAL"); c.execute("PRAGMA synchronous=OFF")
cols="(id INTEGER PRIMARY KEY, email TEXT NOT NULL, grp INTEGER NOT NULL, score INTEGER NOT NULL, note TEXT NOT NULL)"
for t in ("items","plain"): c.execute(f"CREATE TABLE {t} {cols}")
c.execute("CREATE UNIQUE INDEX by_email ON items(email)"); c.execute("CREATE INDEX by_grp_score ON items(grp, score)"); c.execute("CREATE INDEX by_score ON items(score)")
g=n//16
for t in ("items","plain"):
    for s in range(0,n,800):
        c.execute("BEGIN"); c.executemany(f"INSERT INTO {t} VALUES(?,?,?,?,?)",((i,f"u{i:08d}@x.test",i%g,i*7919%n,"indexed-fixture-row-note") for i in range(s,min(n,s+800)))); c.execute("COMMIT")
c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
for r in c.execute("select name, sum(pagetype='leaf'), sum(pagetype='internal'), sum(ncell), round(1.0*sum(payload+ncell*2)/sum(ncell),1), round(1.0-1.0*sum(unused)/sum(pgsize),2) from dbstat group by name"): print(r)
print(c.execute("PRAGMA page_count").fetchone())
