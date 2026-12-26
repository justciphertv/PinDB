//! Minimal SQLite binding for the benchmark.
use std::{ffi::{CStr, CString, c_char, c_int, c_void}, ptr};
unsafe extern "C" {
    fn sqlite3_open_v2(p: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_busy_timeout(db: *mut c_void, ms: c_int) -> c_int;
    fn sqlite3_file_control(db: *mut c_void, n: *const c_char, op: c_int, a: *mut c_void) -> c_int;
    fn sqlite3_exec(db: *mut c_void, s: *const c_char, cb: *const c_void, a: *mut c_void, e: *mut *mut c_char) -> c_int;
    fn sqlite3_prepare_v2(db: *mut c_void, s: *const c_char, n: c_int, st: *mut *mut c_void, t: *mut *const c_char) -> c_int;
    fn sqlite3_step(s: *mut c_void) -> c_int;
    fn sqlite3_reset(s: *mut c_void) -> c_int;
    fn sqlite3_finalize(s: *mut c_void) -> c_int;
    fn sqlite3_bind_int64(s: *mut c_void, i: c_int, v: i64) -> c_int;
    fn sqlite3_bind_text(s: *mut c_void, i: c_int, v: *const c_char, n: c_int, d: *const c_void) -> c_int;
    fn sqlite3_column_int64(s: *mut c_void, i: c_int) -> i64;
    fn sqlite3_column_text(s: *mut c_void, i: c_int) -> *const c_char;
    fn sqlite3_column_bytes(s: *mut c_void, i: c_int) -> c_int;
    fn sqlite3_errmsg(db: *mut c_void) -> *const c_char;
    fn sqlite3_libversion() -> *const c_char;
}
pub const BUSY: i32 = 5;
#[derive(Debug)]
pub struct Err { pub code: i32, pub msg: String }
pub type R<T> = Result<T, Err>;
pub fn version() -> String { unsafe { CStr::from_ptr(sqlite3_libversion()) }.to_string_lossy().into() }
pub struct Conn(*mut c_void);
unsafe impl Send for Conn {}
pub struct Stmt { s: *mut c_void, db: *mut c_void }
fn err(db: *mut c_void, code: i32) -> Err {
    Err { code: code & 255, msg: unsafe { CStr::from_ptr(sqlite3_errmsg(db)) }.to_string_lossy().into() }
}
impl Conn {
    /// WAL, synchronous=FULL, 8 KiB pages and an 8,168-frame checkpoint, as the gate harnesses use. The WAL
    /// file is kept on close so every cell overwrites an already allocated log, as PinDB does by default.
    pub fn open(path: &str, cache_kib: usize, timeout_ms: i32) -> R<Conn> {
        let c = CString::new(path).unwrap();
        let mut db = ptr::null_mut();
        let rc = unsafe { sqlite3_open_v2(c.as_ptr(), &mut db, 0x2 | 0x4 | 0x8000, ptr::null()) };
        if rc != 0 { return Err(err(db, rc)); }
        unsafe { sqlite3_busy_timeout(db, timeout_ms) };
        let conn = Conn(db);
        conn.exec("PRAGMA page_size=8192")?;
        conn.exec("PRAGMA journal_mode=WAL")?;
        conn.exec("PRAGMA synchronous=FULL")?;
        conn.exec("PRAGMA wal_autocheckpoint=8168")?;
        conn.exec(&format!("PRAGMA cache_size=-{cache_kib}"))?;
        let mut on: c_int = 1;
        let rc = unsafe { sqlite3_file_control(db, ptr::null(), 10, (&raw mut on).cast()) };
        if rc != 0 { return Err(err(db, rc)); }
        Ok(conn)
    }
    pub fn exec(&self, sql: &str) -> R<()> {
        let c = CString::new(sql).unwrap();
        match unsafe { sqlite3_exec(self.0, c.as_ptr(), ptr::null(), ptr::null_mut(), ptr::null_mut()) } {
            0 => Ok(()), rc => Err(err(self.0, rc)),
        }
    }
    pub fn prepare(&self, sql: &str) -> R<Stmt> {
        // `$1` is a *named* parameter in SQLite, numbered by first appearance; `?1` is positional.
        let sql = sql.replace('$', "?");
        let mut s = ptr::null_mut();
        let rc = unsafe { sqlite3_prepare_v2(self.0, sql.as_ptr().cast(), sql.len() as c_int, &mut s, ptr::null_mut()) };
        if rc != 0 { return Err(err(self.0, rc)); }
        Ok(Stmt { s, db: self.0 })
    }
}
impl Drop for Conn { fn drop(&mut self) { let rc = unsafe { sqlite3_close(self.0) }; assert_eq!(rc, 0, "close"); } }
pub enum P<'a> { I(i64), T(&'a [u8]) }
impl Stmt {
    /// Binds, steps to completion, hands every row to `row`, and always resets.
    pub fn run(&mut self, params: &[P], mut row: impl FnMut(&Stmt)) -> R<()> {
        for (i, p) in params.iter().enumerate() {
            let i = i as c_int + 1;
            let rc = unsafe { match p {
                P::I(v) => sqlite3_bind_int64(self.s, i, *v),
                // Static: the slice outlives the step below.
                P::T(b) => sqlite3_bind_text(self.s, i, b.as_ptr().cast(), b.len() as c_int, ptr::null()),
            } };
            if rc != 0 { return Err(err(self.db, rc)); }
        }
        let out = loop {
            match unsafe { sqlite3_step(self.s) } { 100 => row(self), 101 => break Ok(()), rc => break Err(err(self.db, rc)) }
        };
        unsafe { sqlite3_reset(self.s) };
        out
    }
    pub fn int(&self, i: i32) -> i64 { unsafe { sqlite3_column_int64(self.s, i) } }
    pub fn text(&self, i: i32) -> &[u8] {
        unsafe { let p = sqlite3_column_text(self.s, i); std::slice::from_raw_parts(p.cast(), sqlite3_column_bytes(self.s, i) as usize) }
    }
}
impl Drop for Stmt { fn drop(&mut self) { unsafe { sqlite3_finalize(self.s) }; } }
