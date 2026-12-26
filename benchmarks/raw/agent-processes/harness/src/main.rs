//! Throwaway multi-process "agents saving history" benchmark. See README.md for the design.
mod sqlite;
use pincore::{
    btree::BufferPoolConfig, database::{DatabaseError, TransactionConfig},
    relational::{KeyFormat, RelationalDatabase, RowFormat, Value}, wal::WalIdentity,
    wal_file::{WalPosition, WalStart}, wal_v2::WalFormat,
};
use pinsql::{PreparedStatement, QueryResult, Session};
use sqlite::{Conn, P, Stmt};
use std::{
    env, fs, io::{self, BufReader, Read, Write}, os::unix::net::{UnixListener, UnixStream}, path::Path,
    process::{Child, Command}, sync::mpsc, thread, time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

type Res<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
const SESSIONS: i64 = 4096;
const PRELOAD: i64 = 10;
const BODY: usize = 1024;
const BULK_ROWS: usize = 2000;
const FILE_ROW: usize = 200; // 64 path bytes, 136 content bytes
const CACHE_KIB: usize = 64 * 1024;
const DDL: [&str; 5] = [
    "CREATE TABLE sessions (id BIGINT PRIMARY KEY, updated BIGINT NOT NULL, msg_count BIGINT NOT NULL)",
    "CREATE TABLE messages (id BIGINT PRIMARY KEY, session_id BIGINT NOT NULL, seq BIGINT NOT NULL, body TEXT NOT NULL)",
    "CREATE INDEX by_session ON messages (session_id, seq)",
    "CREATE TABLE usage_total (id BIGINT PRIMARY KEY, n BIGINT NOT NULL)",
    "CREATE TABLE files (id BIGINT PRIMARY KEY, path TEXT NOT NULL, content TEXT NOT NULL)",
];
const INS_MSG: &str = "INSERT INTO messages (id, session_id, seq, body) VALUES ($1, $2, $3, $4)";
const UPD_SES: &str = "UPDATE sessions SET updated = $2, msg_count = msg_count + 1 WHERE id = $1";
const UPD_HOT: &str = "UPDATE usage_total SET n = n + 1 WHERE id = $1";
const INS_FILE: &str = "INSERT INTO files (id, path, content) VALUES ($1, $2, $3)";
const TAIL: &str = "SELECT seq, body FROM messages WHERE session_id = $1 AND seq >= $2 ORDER BY seq";
const PEEK: &str = "SELECT msg_count FROM sessions WHERE id = $1";

fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64 }
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12; self.0 ^= self.0 << 25; self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}
fn text(rng: &mut Rng, len: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(len + 8);
    while v.len() < len { for b in rng.next().to_le_bytes() { v.push(b'a' + b % 26); } }
    v.truncate(len); v
}

struct Append<'a> { id: i64, session: i64, seq: i64, hot: bool, body: &'a [u8] }
/// Each call is one durable transaction. `Ok(n)` is the number of retries; `Err("busy")` a refused lock.
trait Db {
    fn append(&mut self, a: &Append) -> Res<u64>;
    fn tail(&mut self, session: i64, from: i64) -> Res<Vec<u8>>;
    fn bulk(&mut self, base: i64, rows: &[u8]) -> Res<u64>;
}
fn sq<T>(r: sqlite::R<T>) -> Res<T> {
    r.map_err(|e| if e.code == sqlite::BUSY { "busy".into() } else { format!("sqlite {}: {}", e.code, e.msg).into() })
}

// ---- SQLite ----
struct SqWrite { ins: Stmt, ses: Stmt, hot: Stmt, file: Stmt, peek: Stmt, tail: Stmt, conn: Conn, naive: bool }
impl SqWrite {
    fn open(path: &str, cache: usize, naive: bool) -> Res<Self> {
        let conn = sq(Conn::open(path, cache, if naive { 5_000 } else { 60_000 }))?;
        let p = |s| sq(conn.prepare(s));
        Ok(Self { ins: p(INS_MSG)?, ses: p(UPD_SES)?, hot: p(UPD_HOT)?, file: p(INS_FILE)?, peek: p(PEEK)?, tail: p(TAIL)?, conn, naive })
    }
    fn append_in(&mut self, a: &Append) -> sqlite::R<()> {
        self.ins.run(&[P::I(a.id), P::I(a.session), P::I(a.seq), P::T(a.body)], |_| ())?;
        self.ses.run(&[P::I(a.session), P::I(a.id)], |_| ())?;
        if a.hot { self.hot.run(&[P::I(1)], |_| ())?; }
        Ok(())
    }
    fn bulk_in(&mut self, base: i64, rows: &[u8]) -> sqlite::R<()> {
        for (i, r) in rows.chunks(FILE_ROW).enumerate() {
            self.file.run(&[P::I(base + i as i64), P::T(&r[..64]), P::T(&r[64..])], |_| ())?;
        }
        Ok(())
    }
    fn tx(&mut self, f: impl FnOnce(&mut Self) -> sqlite::R<()>) -> Res<u64> {
        sq(self.conn.exec(if self.naive { "BEGIN" } else { "BEGIN IMMEDIATE" }))?;
        let r = f(self).and_then(|()| self.conn.exec("COMMIT"));
        if r.is_err() { let _ = self.conn.exec("ROLLBACK"); }
        sq(r)?; Ok(0)
    }
}
impl Db for SqWrite {
    fn append(&mut self, a: &Append) -> Res<u64> {
        self.tx(|s| {
            // The common application shape: read first, then write, in a deferred transaction.
            if s.naive { s.peek.run(&[P::I(a.session)], |_| ())?; }
            s.append_in(a)
        })
    }
    fn tail(&mut self, session: i64, from: i64) -> Res<Vec<u8>> {
        let mut out = Vec::new();
        sq(self.tail.run(&[P::I(session), P::I(from)], |s| { out.extend(s.int(0).to_le_bytes()); out.extend(s.text(1)); }))?;
        Ok(out)
    }
    fn bulk(&mut self, base: i64, rows: &[u8]) -> Res<u64> { self.tx(|s| s.bulk_in(base, rows)) }
}

// ---- PinDB ----
fn pin_config(gate: bool) -> TransactionConfig {
    TransactionConfig {
        buffer_pool: BufferPoolConfig { memory_budget_bytes: CACHE_KIB << 10, ..BufferPoolConfig::default() },
        wal_format: if gate { WalFormat::V2_DEFAULT } else { WalFormat::V1 },
        ..TransactionConfig::default()
    }
}
const START: WalStart = WalStart { identity: WalIdentity { database_id: [0x5e; 16], epoch: 1 }, position: WalPosition { first_lsn: 1, commit_sequence: 1 } };
fn pin_open(dir: &str, gate: bool, create: bool) -> Res<RelationalDatabase> {
    let (t, w) = (format!("{dir}/tree"), format!("{dir}/wal"));
    Ok(if create {
        let (k, r) = if gate { (KeyFormat::V2, RowFormat::V3) } else { (KeyFormat::V1, RowFormat::Current) };
        RelationalDatabase::create_with_formats(t, w, 1 << 20, START, pin_config(gate), k, r)?
    } else { RelationalDatabase::open(t, w, 1 << 20, START, pin_config(gate))? })
}
struct Pin<'d> { s: Session<'d>, ins: PreparedStatement, ses: PreparedStatement, hot: PreparedStatement, file: PreparedStatement, tail: PreparedStatement }
fn i(v: i64) -> Value { Value::Int64(v) }
fn t(b: &[u8]) -> Value { Value::Text(std::str::from_utf8(b).unwrap().into()) }
fn retryable(e: &(dyn std::error::Error + 'static)) -> bool {
    let mut at = Some(e);
    while let Some(x) = at {
        if let Some(pincore::relational::Error::Storage(DatabaseError::Conflict | DatabaseError::HistoryFull | DatabaseError::SnapshotBusy | DatabaseError::QueueFull)) = x.downcast_ref() { return true; }
        at = x.source();
    }
    false
}
impl<'d> Pin<'d> {
    fn new(db: &'d RelationalDatabase) -> Res<Self> {
        let mut s = Session::new(db);
        Ok(Self { ins: s.prepare(INS_MSG)?, ses: s.prepare(UPD_SES)?, hot: s.prepare(UPD_HOT)?, file: s.prepare(INS_FILE)?, tail: s.prepare(TAIL)?, s })
    }
    fn tx(&mut self, mut f: impl FnMut(&mut Self) -> pinsql::Result<()>) -> Res<u64> {
        let mut retries = 0;
        loop {
            self.s.execute("BEGIN", &[])?;
            match f(self).and_then(|()| self.s.execute("COMMIT", &[]).map(|_| ())) {
                Ok(()) => return Ok(retries),
                Err(e) => {
                    if self.s.in_transaction() { self.s.execute("ROLLBACK", &[])?; }
                    if !retryable(&e) { return Err(e.into()); }
                    retries += 1;
                }
            }
        }
    }
}
impl Db for Pin<'_> {
    fn append(&mut self, a: &Append) -> Res<u64> {
        let msg = [i(a.id), i(a.session), i(a.seq), t(a.body)];
        self.tx(|p| {
            p.s.execute_prepared(&mut p.ins, &msg)?;
            p.s.execute_prepared(&mut p.ses, &[i(a.session), i(a.id)])?;
            if a.hot { p.s.execute_prepared(&mut p.hot, &[i(1)])?; }
            Ok(())
        })
    }
    fn tail(&mut self, session: i64, from: i64) -> Res<Vec<u8>> {
        let QueryResult::Select { rows, .. } = self.s.execute_prepared(&mut self.tail, &[i(session), i(from)])? else { return Err("select".into()) };
        let mut out = Vec::new();
        for n in 0..rows.len() {
            let r = rows.get(n).unwrap();
            let (Value::Int64(seq), Value::Text(b)) = (&r[0], &r[1]) else { return Err("type".into()) };
            out.extend(seq.to_le_bytes()); out.extend(b.as_bytes());
        }
        Ok(out)
    }
    fn bulk(&mut self, base: i64, rows: &[u8]) -> Res<u64> {
        self.tx(|p| {
            for (n, r) in rows.chunks(FILE_ROW).enumerate() { p.s.execute_prepared(&mut p.file, &[i(base + n as i64), t(&r[..64]), t(&r[64..])])?; }
            Ok(())
        })
    }
}

// ---- Service: Unix socket, one thread per client, identical protocol for both engines ----
fn send(w: &mut impl Write, op: u8, a: [i64; 3], body: &[u8]) -> io::Result<()> {
    let mut m = Vec::with_capacity(29 + body.len());
    m.push(op); for v in a { m.extend(v.to_le_bytes()); } m.extend((body.len() as u32).to_le_bytes()); m.extend(body);
    w.write_all(&m)
}
fn recv(r: &mut impl Read, body: &mut Vec<u8>) -> io::Result<(u8, [i64; 3])> {
    let mut h = [0; 29]; r.read_exact(&mut h)?;
    let n = |k: usize| i64::from_le_bytes(h[k..k + 8].try_into().unwrap());
    body.resize(u32::from_le_bytes(h[25..29].try_into().unwrap()) as usize, 0); r.read_exact(body)?;
    Ok((h[0], [n(1), n(9), n(17)]))
}
fn serve_one(stream: UnixStream, db: &mut dyn Db) -> Res<()> {
    let (mut r, mut w, mut body) = (BufReader::new(stream.try_clone()?), stream, Vec::new());
    loop {
        let (op, a) = match recv(&mut r, &mut body) { Ok(x) => x, Err(_) => return Ok(()) };
        let out = match op {
            1 | 2 => (db.append(&Append { id: a[0], session: a[1], seq: a[2], hot: op == 2, body: &body })?, Vec::new()),
            3 => (0, db.tail(a[0], a[1])?),
            _ => (db.bulk(a[0], &body)?, Vec::new()),
        };
        send(&mut w, 0, [out.0 as i64, 0, 0], &out.1)?;
    }
}
enum Job { Append { id: i64, session: i64, seq: i64, hot: bool, body: Vec<u8> }, Bulk { base: i64, rows: Vec<u8> } }
type Queued = (Job, mpsc::SyncSender<Result<(), String>>);
/// SQLite behind the service: one writer thread that commits everything waiting as one transaction (group
/// commit, one savepoint per request), and a read connection per client.
struct SqClient { read: SqWrite, jobs: mpsc::Sender<Queued> }
impl SqClient {
    fn submit(&self, job: Job) -> Res<u64> {
        let (tx, rx) = mpsc::sync_channel(1);
        self.jobs.send((job, tx)).map_err(|_| "writer gone")?;
        rx.recv()??; Ok(0)
    }
}
impl Db for SqClient {
    fn append(&mut self, a: &Append) -> Res<u64> { self.submit(Job::Append { id: a.id, session: a.session, seq: a.seq, hot: a.hot, body: a.body.to_vec() }) }
    fn tail(&mut self, s: i64, f: i64) -> Res<Vec<u8>> { self.read.tail(s, f) }
    fn bulk(&mut self, base: i64, rows: &[u8]) -> Res<u64> { self.submit(Job::Bulk { base, rows: rows.to_vec() }) }
}
fn sq_writer(path: &str, jobs: mpsc::Receiver<Queued>) -> Res<()> {
    let mut w = SqWrite::open(path, CACHE_KIB / 2, false)?;
    while let Ok(first) = jobs.recv() {
        let mut group = vec![first];
        while group.len() < 64 { match jobs.try_recv() { Ok(j) => group.push(j), Err(_) => break } }
        sq(w.conn.exec("BEGIN IMMEDIATE"))?;
        let mut results = Vec::new();
        for (job, _) in &group {
            sq(w.conn.exec("SAVEPOINT s"))?;
            let r = match job {
                Job::Append { id, session, seq, hot, body } => w.append_in(&Append { id: *id, session: *session, seq: *seq, hot: *hot, body }),
                Job::Bulk { base, rows } => w.bulk_in(*base, rows),
            };
            if r.is_err() { sq(w.conn.exec("ROLLBACK TO s"))?; }
            sq(w.conn.exec("RELEASE s"))?;
            results.push(r.map_err(|e| e.msg));
        }
        sq(w.conn.exec("COMMIT"))?; // durable before any reply
        for ((_, reply), r) in group.into_iter().zip(results) { let _ = reply.send(r); }
    }
    Ok(())
}
fn serve(arm: &str, dir: &str, clients: usize) -> Res<()> {
    let sock = format!("{dir}/sock"); let _ = fs::remove_file(&sock);
    let fail = |r: Res<()>| if let Err(e) = r { eprintln!("service: {e}"); std::process::exit(3) };
    if arm == "sqlite-service" {
        let path = format!("{dir}/db"); let (tx, rx) = mpsc::channel();
        thread::scope(|sc| -> Res<()> {
            let p = &path; sc.spawn(move || fail(sq_writer(p, rx)));
            let l = UnixListener::bind(&sock)?;
            for _ in 0..clients {
                let (s, _) = l.accept()?; let jobs = tx.clone();
                sc.spawn(move || fail((|| serve_one(s, &mut SqClient { read: SqWrite::open(p, CACHE_KIB / 2 / clients, false)?, jobs }))()));
            }
            drop(tx); Ok(())
        })
    } else {
        let db = pin_open(dir, arm == "pindb-service", false)?;
        thread::scope(|sc| -> Res<()> {
            let l = UnixListener::bind(&sock)?;
            for _ in 0..clients { let (s, _) = l.accept()?; let db = &db; sc.spawn(move || fail((|| serve_one(s, &mut Pin::new(db)?))())); }
            Ok(())
        })?;
        db.shutdown()?; Ok(())
    }
}
struct Remote { r: BufReader<UnixStream>, w: UnixStream, buf: Vec<u8> }
impl Remote {
    fn call(&mut self, op: u8, a: [i64; 3], body: &[u8]) -> Res<u64> { send(&mut self.w, op, a, body)?; Ok(recv(&mut self.r, &mut self.buf)?.1[0] as u64) }
}
impl Db for Remote {
    fn append(&mut self, a: &Append) -> Res<u64> { self.call(if a.hot { 2 } else { 1 }, [a.id, a.session, a.seq], a.body) }
    fn tail(&mut self, s: i64, f: i64) -> Res<Vec<u8>> { self.call(3, [s, f, 0], &[])?; Ok(std::mem::take(&mut self.buf)) }
    fn bulk(&mut self, base: i64, rows: &[u8]) -> Res<u64> { self.call(4, [base, 0, 0], rows) }
}

// ---- Agent process ----
/// kind: sat | paced | hot | bulk (the indexer). Writes `kind latency_ns` lines after a summary line.
fn client(a: &[String]) -> Res<()> {
    let (arm, dir, kind, out) = (&a[0], &a[1], a[2].as_str(), &a[3]);
    let (cid, clients, start, ms): (i64, usize, u64, u64) = (a[4].parse()?, a[5].parse()?, a[6].parse()?, a[7].parse()?);
    let mut db: Box<dyn Db> = if arm.ends_with("service") || arm.ends_with("defaults") {
        let w = UnixStream::connect(format!("{dir}/sock"))?;
        Box::new(Remote { r: BufReader::new(w.try_clone()?), w, buf: Vec::new() })
    } else { Box::new(SqWrite::open(&format!("{dir}/db"), CACHE_KIB / clients, arm == "sqlite-naive")?) };
    let mut rng = Rng(0x9E37_79B9 ^ (cid as u64 + 1).wrapping_mul(0x1234_5677) | 1);
    let mut lines = String::new();
    let (mut acked, mut retries, mut busy, mut other) = (0i64, 0u64, 0u64, String::from("-"));
    if now() > start { return Err("started late".into()); }
    thread::sleep(Duration::from_nanos(start - now()));
    let end = start + ms * 1_000_000;
    if kind == "paced" { thread::sleep(Duration::from_millis(rng.next() % 100)); }
    let mut finished = start;
    while now() < end {
        if kind == "bulk" {
            let rows = text(&mut rng, BULK_ROWS * FILE_ROW);
            let s = Instant::now();
            match db.bulk((cid << 32) + acked * BULK_ROWS as i64, &rows) {
                Ok(r) => { retries += r; acked += 1; lines += &format!("B {}\n", s.elapsed().as_nanos()); }
                Err(e) if e.to_string() == "busy" => busy += 1,
                Err(e) => { other = e.to_string(); break; }
            }
            finished = now(); thread::sleep(Duration::from_millis(100)); continue;
        }
        let body = text(&mut rng, BODY);
        let (session, seq) = (cid * 4 + acked % 4, PRELOAD + acked / 4);
        let s = Instant::now();
        match db.append(&Append { id: (cid << 32) + acked, session, seq, hot: kind == "hot", body: &body }) {
            Ok(r) => { retries += r; acked += 1; lines += &format!("W {}\n", s.elapsed().as_nanos()); }
            Err(e) if e.to_string() == "busy" => { busy += 1; lines += &format!("E {}\n", s.elapsed().as_nanos()); }
            Err(e) => { other = e.to_string(); break; }
        }
        finished = now();
        if kind == "paced" {
            let from = (seq - 19).max(0);
            let s = Instant::now(); let got = db.tail(session, from)?; let ns = s.elapsed().as_nanos();
            // Only this process writes the session, so it must see all its own acknowledged rows.
            let want = PRELOAD + acked / 4 + i64::from(acked % 4 > session % 4) - from;
            if got.len() as i64 != want * (BODY as i64 + 8) { return Err(format!("tail: {} bytes, wanted {want} rows", got.len()).into()); }
            lines += &format!("R {ns}\n");
            thread::sleep(Duration::from_millis(50 + rng.next() % 100));
        }
    }
    fs::write(out, format!("{acked} {retries} {busy} {finished} {}\n{lines}", other.replace(' ', "_")))?;
    Ok(())
}

// ---- Orchestrator ----
fn load(arm: &str, dir: &str) -> Res<()> {
    let pin = arm.starts_with("pindb"); let mut rng = Rng(77);
    let ids: Vec<i64> = (0..SESSIONS * PRELOAD).collect();
    // Fixture ids are negative so they never meet an agent's ids.
    if pin {
        let db = pin_open(dir, arm == "pindb-service", true)?;
        { let mut s = Session::new(&db);
          for d in DDL { s.execute(d, &[])?; }
          s.execute("INSERT INTO usage_total (id, n) VALUES (1, 0)", &[])?;
          let mut ses = s.prepare("INSERT INTO sessions (id, updated, msg_count) VALUES ($1, 0, $2)")?; let mut m = s.prepare(INS_MSG)?;
          for c in (0..SESSIONS).collect::<Vec<_>>().chunks(500) { s.execute("BEGIN", &[])?; for &x in c { s.execute_prepared(&mut ses, &[i(x), i(PRELOAD)])?; } s.execute("COMMIT", &[])?; }
          for c in ids.chunks(500) { s.execute("BEGIN", &[])?; for &x in c { s.execute_prepared(&mut m, &[i(x - (1 << 40)), i(x / PRELOAD), i(x % PRELOAD), t(&text(&mut rng, BODY))])?; } s.execute("COMMIT", &[])?; } }
        db.shutdown()?;
    } else {
        let c = sq(Conn::open(&format!("{dir}/db"), CACHE_KIB, 0))?;
        for d in DDL { sq(c.exec(&d.replace("BIGINT PRIMARY", "INTEGER PRIMARY")))?; }
        sq(c.exec("INSERT INTO usage_total VALUES (1, 0)"))?;
        let mut ses = sq(c.prepare("INSERT INTO sessions VALUES ($1, 0, $2)"))?; let mut m = sq(c.prepare(INS_MSG))?;
        sq(c.exec("BEGIN"))?; for x in 0..SESSIONS { sq(ses.run(&[P::I(x), P::I(PRELOAD)], |_| ()))?; } sq(c.exec("COMMIT"))?;
        for ch in ids.chunks(500) { sq(c.exec("BEGIN"))?; for &x in ch { sq(m.run(&[P::I(x - (1 << 40)), P::I(x / PRELOAD), P::I(x % PRELOAD), P::T(&text(&mut rng, BODY))], |_| ()))?; } sq(c.exec("COMMIT"))?; }
    }
    Ok(())
}
const CHECKS: [&str; 4] = ["SELECT COUNT(*) FROM messages", "SELECT SUM(msg_count) FROM sessions", "SELECT COUNT(*) FROM files", "SELECT SUM(n) FROM usage_total"];
/// Totals plus, per agent id, its stored message count. Also runs each engine's integrity check.
fn audit(arm: &str, dir: &str, cids: &[i64]) -> Res<([i64; 4], Vec<i64>)> {
    let mut q: Vec<String> = CHECKS.iter().map(|s| (*s).into()).collect();
    for c in cids { q.push(format!("SELECT COUNT(*) FROM messages WHERE id >= {} AND id < {}", c << 32, (c + 1) << 32)); }
    let mut v = Vec::new();
    if arm.starts_with("pindb") {
        let db = pin_open(dir, arm == "pindb-service", false)?;
        { let mut s = Session::new(&db);
          for x in &q { let QueryResult::Select { rows, .. } = s.execute(x, &[])? else { return Err("audit".into()) }; let Value::Int64(n) = rows.get(0).unwrap()[0] else { return Err("audit".into()) }; v.push(n); } }
        { let r = db.begin_read()?; let c = r.open_table("public", "messages")?.verify_indexes()?;
          if c.missing + c.unbuilt + c.mismatched + c.unexpected != 0 || c.rows as i64 != v[0] { return Err(format!("{c:?}").into()); } }
        db.shutdown()?;
    } else {
        let c = sq(Conn::open(&format!("{dir}/db"), CACHE_KIB, 0))?;
        for x in &q { let mut n = -1; sq(sq(c.prepare(x))?.run(&[], |s| n = s.int(0)))?; v.push(n); }
        let mut ok = false; sq(sq(c.prepare("PRAGMA integrity_check"))?.run(&[], |s| ok = s.text(0) == b"ok"))?;
        if !ok { return Err("integrity_check".into()); }
    }
    Ok((v[..4].try_into()?, v[4..].to_vec()))
}
fn pick(v: &[u64], p: f64) -> f64 { if v.is_empty() { return f64::NAN } v[((v.len() as f64 * p).ceil() as usize).max(1) - 1] as f64 / 1e6 }
fn main() -> Res<()> {
    let a: Vec<String> = env::args().skip(1).collect();
    match a[0].as_str() {
        "serve" => return serve(&a[1], &a[2], a[3].parse()?),
        "client" => return client(&a[1..]),
        "version" => { println!("{}", sqlite::version()); return Ok(()); }
        _ => {}
    }
    // run <workdir> <round> <arm> <scale-percent>
    let (work, round, arm, scale): (&str, &str, &str, u64) = (&a[1], &a[2], &a[3], a[4].parse()?);
    let dir = format!("{work}/{arm}-{round}"); fs::create_dir_all(&dir)?;
    load(arm, &dir)?;
    let service = arm.ends_with("service") || arm.ends_with("defaults");
    let mut cells = vec![("sat", 1, 4000), ("sat", 4, 4000), ("sat", 8, 4000), ("sat", 16, 4000), ("sat", 32, 4000), ("paced", 8, 10000), ("paced", 32, 10000), ("hot", 8, 4000), ("bulk", 9, 10000)];
    if service { cells.push(("crash", 8, 3000)); }
    let me = env::current_exe()?; let mut cid = 0i64; let mut want = [SESSIONS * PRELOAD, SESSIONS * PRELOAD, 0, 0];
    for (cell, n, ms) in cells {
        let ms = ms * scale / 100;
        let mut svc: Option<Child> = None;
        if service {
            let _ = fs::remove_file(format!("{dir}/sock"));
            svc = Some(Command::new(&me).args(["serve", arm, &dir, &n.to_string()]).spawn()?);
            while !Path::new(&format!("{dir}/sock")).exists() { thread::sleep(Duration::from_millis(5)); }
            thread::sleep(Duration::from_millis(50));
        }
        let start = now() + 1_500_000_000;
        let first = cid; let mut kids = Vec::new();
        for k in 0..n {
            let kind = match cell { "bulk" => if k == 0 { "bulk" } else { "paced" }, "crash" => "sat", c => c };
            let out = format!("{dir}/out-{cid}");
            kids.push((cid, kind, out.clone(), Command::new(&me).args(["client", arm, &dir, kind, &out, &cid.to_string(), &n.to_string(), &start.to_string(), &ms.to_string()]).spawn()?));
            cid += 1;
        }
        if cell == "crash" { thread::sleep(Duration::from_nanos(start + ms * 500_000 - now())); let s = svc.as_mut().unwrap(); s.kill()?; s.wait()?; }
        let (mut w, mut r, mut b, mut e) = (vec![], vec![], vec![], vec![]);
        let (mut retries, mut busy, mut last) = (0u64, 0u64, start); let mut acks = Vec::new();
        for (id, kind, out, mut kid) in kids {
            if !kid.wait()?.success() { return Err(format!("{arm} {cell} client {id} failed").into()); }
            let s = fs::read_to_string(&out)?; fs::remove_file(&out)?; let mut it = s.lines();
            let h: Vec<&str> = it.next().unwrap().split(' ').collect(); let acked: i64 = h[0].parse()?;
            retries += h[1].parse::<u64>()?; busy += h[2].parse::<u64>()?; last = last.max(h[3].parse()?);
            if (h[4] != "-") != (cell == "crash") { return Err(format!("{arm} {cell} client {id}: {}", h[4]).into()); }
            if kind == "bulk" { want[2] += acked * BULK_ROWS as i64; acks.push(0) } else { want[0] += acked; want[1] += acked; acks.push(acked); if kind == "hot" { want[3] += acked; } }
            for l in it { let ns = l[2..].parse()?; match l.as_bytes()[0] { b'W' => w.push(ns), b'R' => r.push(ns), b'B' => b.push(ns), _ => e.push(ns) } }
        }
        if cell != "crash" { if let Some(s) = svc.as_mut() { if !s.wait()?.success() { return Err("service failed".into()); } } }
        let cids: Vec<i64> = (first..cid).collect();
        let (got, per) = audit(arm, &dir, &cids)?;
        if cell == "crash" {
            // Every acknowledged commit present; at most one unacknowledged in-flight commit per agent.
            let lost = acks.iter().zip(&per).filter(|(a, p)| *p < *a || **p > **a + 1).count();
            let stored: i64 = per.iter().sum(); let acked: i64 = acks.iter().sum();
            if lost != 0 || got[0] != got[1] || got[0] - want[0] != stored - acked { return Err(format!("{arm} CRASH AUDIT: acked {acks:?} stored {per:?} totals {got:?}").into()); }
            eprintln!("{arm} r{round} kill audit ok: acked={acked} stored={stored}");
            continue;
        }
        if got != want || per != acks { return Err(format!("{arm} {cell} AUDIT: got {got:?} want {want:?}").into()); }
        for v in [&mut w, &mut r, &mut b, &mut e] { v.sort_unstable(); }
        let wa: Vec<i64> = acks.iter().copied().skip(usize::from(cell == "bulk")).collect();
        println!("{round},{arm},{cell},{n},{},{:.1},{:.3},{:.3},{:.3},{:.3},{},{:.3},{:.3},{},{:.3},{:.3},{retries},{busy},{},{}",
            w.len(), w.len() as f64 / ((last - start) as f64 / 1e9), pick(&w, 0.5), pick(&w, 0.99), pick(&w, 0.999), pick(&w, 1.0),
            r.len(), pick(&r, 0.5), pick(&r, 0.99), b.len(), pick(&b, 0.5), pick(&b, 1.0), wa.iter().min().unwrap(), wa.iter().max().unwrap());
    }
    Ok(())
}
