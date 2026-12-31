// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Temporary files for sorts and hash joins that outgrow their memory budget (Phase 14I). See
//! `docs/SQL_EXECUTION.md` (spilling).
//!
//! **Where.** One directory for the whole process, like SQLite's `temp_store_directory`: by
//! default `pinsql-spill` in the system temporary directory, set with
//! [`set_spill_directory`]. The first statement of a process that spills makes its own
//! subdirectory there (`pinsql-<pid>-<time>`, readable only by the user where the platform has
//! modes), holding a lock file it keeps locked for the life of the process. It cleans up after
//! processes that ended without doing so, a crash or a kill included: in each other
//! subdirectory named that way whose lock it can take, it deletes the lock and run files, and
//! then the directory if nothing else is in it. It never deletes recursively, so a directory of
//! another program in the same place keeps its contents.
//!
//! **When.** A [`SpillFile`] is deleted when it is dropped, so a statement that succeeds, fails
//! or is cancelled leaves nothing behind. Files hold rows in a private encoding and are never
//! read by another statement or after a restart: they are not part of the database format.
//!
//! **How much.** Each statement may write at most
//! [`Limits::max_spill_bytes`](crate::Limits::max_spill_bytes) to temporary files.

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use pincore::relational::Value;

use crate::exec::context::ExecContext;
use crate::exec::run;
use crate::{Error, ErrorKind, Result};

/// Runs merged in one pass; more are merged in several.
const FAN_IN: usize = 64;

/// Buffer size of each temporary file's reader and writer.
const BUFFER: usize = 64 << 10;

/// The configured directory: `None` until [`set_spill_directory`] is called (the default), then
/// what it was given. The process's own subdirectory, once made.
struct State {
    configured: Option<Option<PathBuf>>,
    root: Option<Arc<Root>>,
}

static STATE: Mutex<State> = Mutex::new(State {
    configured: None,
    root: None,
});

static NEXT_FILE: AtomicU64 = AtomicU64::new(0);

/// Sets the directory where statements write temporary files when a sort or hash join outgrows
/// [`Limits::spill_threshold_bytes`](crate::Limits::spill_threshold_bytes), for the whole
/// process. `None` turns spilling off: such operators then stay in memory, up to
/// [`Limits::max_result_bytes`](crate::Limits::max_result_bytes). The default is `pinsql-spill`
/// in [`std::env::temp_dir`]. Statements already running keep the directory they started with.
/// Each process writes in a subdirectory of its own, `pinsql-<pid>-<time>`, and locks the file
/// `pinsql-spill.lock` in the directory while it cleans up and makes that subdirectory. If the
/// subdirectory is removed from outside, the next statement that needs it makes a new one.
pub fn set_spill_directory(directory: Option<PathBuf>) {
    let mut state = STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    state.configured = Some(directory);
    state.root = None;
}

/// The directory [`set_spill_directory`] set, or the default.
pub fn spill_directory() -> Option<PathBuf> {
    let state = STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    configured(&state)
}

fn configured(state: &State) -> Option<PathBuf> {
    match &state.configured {
        Some(directory) => directory.clone(),
        None => Some(std::env::temp_dir().join("pinsql-spill")),
    }
}

/// This process's subdirectory of the spill directory, and the lock that marks it live.
struct Root {
    path: PathBuf,
    _lock: File,
}

impl Drop for Root {
    fn drop(&mut self) {
        remove_own(&self.path);
    }
}

const LOCK: &str = "lock";
/// The file in the spill directory locked while a process cleans up and makes its own
/// subdirectory.
const BASE_LOCK: &str = "pinsql-spill.lock";
/// The start of the name of each process's subdirectory. Builds before Dec 29, 2026 named them
/// `p<pid>-<time>`, which [`remove_stale`] also recognizes.
const PREFIX: &str = "pinsql-";

/// Whether `name` is `<prefix><digits>-<digits>`.
fn digits_dash_digits(name: &str, prefix: &str) -> bool {
    let Some(rest) = name.strip_prefix(prefix) else {
        return false;
    };
    let Some((pid, time)) = rest.split_once('-') else {
        return false;
    };
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    digits(pid) && digits(time)
}

/// Whether a directory named `name` could be one this module made.
fn ours(name: &str) -> bool {
    digits_dash_digits(name, PREFIX) || digits_dash_digits(name, "p")
}

/// Whether `name` is a temporary file this module writes: `<digits>.run`.
fn run_file(name: &str) -> bool {
    name.strip_suffix(".run")
        .is_some_and(|stem| !stem.is_empty() && stem.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Deletes the lock and run files of a process subdirectory, then the directory if that left it
/// empty. Nothing else is touched, and nothing is deleted recursively: a directory holding any
/// other entry is not one of ours, and stays.
fn remove_own(path: &Path) {
    let Ok(entries) = fs::read_dir(path) else {
        return;
    };
    let mut files = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else {
            return;
        };
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let plain_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if !plain_file || !(name == LOCK || run_file(&name)) {
            return;
        }
        files.push(entry.path());
    }
    for file in files {
        let _ = fs::remove_file(file);
    }
    let _ = fs::remove_dir(path);
}

/// The spill directory a statement uses, fixed when it starts, and the process subdirectory
/// in it that the statement's files go to once it needs one. A later [`set_spill_directory`]
/// does not move a statement that is already running.
pub(crate) struct StatementSpill {
    directory: Option<PathBuf>,
    root: RefCell<Option<Arc<Root>>>,
}

impl StatementSpill {
    /// The directory configured now.
    pub(crate) fn now() -> Self {
        Self {
            directory: spill_directory(),
            root: RefCell::new(None),
        }
    }

    fn root(&self) -> Result<Option<Arc<Root>>> {
        let Some(directory) = &self.directory else {
            return Ok(None);
        };
        if let Some(root) = &*self.root.borrow() {
            return Ok(Some(Arc::clone(root)));
        }
        let root = root_for(directory)?;
        *self.root.borrow_mut() = Some(Arc::clone(&root));
        Ok(Some(root))
    }

    /// Forgets the subdirectory once it has been removed from outside (see [`forget_root`]).
    fn forget(&self, gone: &Arc<Root>) {
        self.root.borrow_mut().take();
        forget_root(gone);
    }
}

/// This process's subdirectory of `base`, made on first use. The one in the configured
/// directory is shared by the process's statements; one in a directory configured before is
/// made for the statement that still uses it.
fn root_for(base: &Path) -> Result<Arc<Root>> {
    let mut state = STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if configured(&state).as_deref() != Some(base) {
        drop(state);
        return make_root(base);
    }
    if let Some(root) = &state.root {
        return Ok(Arc::clone(root));
    }
    let root = make_root(base)?;
    state.root = Some(Arc::clone(&root));
    Ok(root)
}

fn make_root(base: &Path) -> Result<Arc<Root>> {
    fs::create_dir_all(base).map_err(io_error)?;
    // Held while this process cleans up and makes its subdirectory, so another process doing
    // the same cannot take a subdirectory whose lock is not yet held for one left behind.
    let guard = private_file()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(base.join(BASE_LOCK))
        .map_err(io_error)?;
    guard.lock().map_err(io_error)?;
    remove_stale(base);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let path = base.join(format!("{PREFIX}{}-{nanos}", std::process::id()));
    private_dir().create(&path).map_err(io_error)?;
    let lock = private_file()
        .write(true)
        .create_new(true)
        .open(path.join(LOCK))
        .map_err(io_error)?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Err(Error::new(
                ErrorKind::Engine,
                "temporary file directory is locked by another process",
            ));
        }
        Err(TryLockError::Error(error)) => return Err(io_error(error)),
    }
    drop(guard);
    Ok(Arc::new(Root { path, _lock: lock }))
}

/// Forgets this process's subdirectory once it has been removed from outside, as a cleaner of
/// the temporary folder may do: the next [`root`] makes a new one. Files still open in the old
/// one keep it until they are dropped.
fn forget_root(gone: &Arc<Root>) {
    let mut state = STATE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if state
        .root
        .as_ref()
        .is_some_and(|root| Arc::ptr_eq(root, gone))
    {
        state.root = None;
    }
}

/// Removes what this module left in the subdirectories of `base` whose lock file nobody holds:
/// their process ended. Only a directory named as this module names them is looked at, and in
/// it only the lock and run files are deleted (see [`remove_own`]), so a directory of another
/// program's that happens to sit in `base` keeps all of its contents. A subdirectory without a
/// lock file is one still being made, or not ours, and stays.
pub(crate) fn remove_stale(base: &Path) {
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) || !ours(&name.to_string_lossy()) {
            continue;
        }
        let path = entry.path();
        let Ok(lock) = OpenOptions::new().write(true).open(path.join(LOCK)) else {
            continue;
        };
        if lock.try_lock().is_ok() {
            drop(lock);
            remove_own(&path);
        }
    }
}

/// A builder for a directory only this user can enter, where the platform has such modes: the
/// files hold rows of the user's tables.
fn private_dir() -> fs::DirBuilder {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder
}

/// Options for a file only this user can read, where the platform has such modes.
fn private_file() -> OpenOptions {
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
}

fn io_error(error: io::Error) -> Error {
    Error::new(ErrorKind::Engine, format!("temporary file: {error}"))
}

fn spill_limit() -> Error {
    Error::new(
        ErrorKind::LimitExceeded,
        "statement exceeds its temporary file limit",
    )
}

/// Whether operators of this statement may write temporary files.
pub(crate) fn enabled(ctx: &ExecContext<'_>) -> bool {
    ctx.spill_at != usize::MAX && ctx.spill.directory.is_some()
}

/// One temporary file: written once, then read from the start. Deleted on drop.
pub(crate) struct SpillFile {
    path: PathBuf,
    writer: Option<BufWriter<File>>,
    reader: Option<BufReader<File>>,
    /// The size of its reader's and writer's buffer.
    buffer: usize,
    /// Bytes written.
    bytes: u64,
    /// Keeps the directory alive while the file is in it.
    _root: Arc<Root>,
}

impl Drop for SpillFile {
    fn drop(&mut self) {
        self.writer = None;
        self.reader = None;
        let _ = fs::remove_file(&self.path);
    }
}

impl SpillFile {
    pub(crate) fn create(ctx: &ExecContext<'_>) -> Result<Self> {
        Self::with_buffer(ctx, BUFFER)
    }

    /// [`SpillFile::create`] with `buffer`-byte buffers.
    fn with_buffer(ctx: &ExecContext<'_>, buffer: usize) -> Result<Self> {
        let open = || -> Result<(Arc<Root>, PathBuf, io::Result<File>)> {
            let root = ctx.spill.root()?.ok_or_else(|| {
                Error::new(
                    ErrorKind::LimitExceeded,
                    "statement exceeds its memory budget and temporary files are off",
                )
            })?;
            let n = NEXT_FILE.fetch_add(1, AtomicOrdering::Relaxed);
            let path = root.path.join(format!("{n}.run"));
            let file = private_file()
                .read(true)
                .write(true)
                .create_new(true)
                .open(&path);
            Ok((root, path, file))
        };
        let (mut root, mut path, mut file) = open()?;
        // The subdirectory was removed from outside: make a new one, once.
        if file
            .as_ref()
            .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
        {
            ctx.spill.forget(&root);
            (root, path, file) = open()?;
        }
        let file = file.map_err(io_error)?;
        Ok(Self {
            path,
            writer: Some(BufWriter::with_capacity(buffer, file)),
            reader: None,
            buffer,
            bytes: 0,
            _root: root,
        })
    }

    /// Appends one record: `keys`, `seq` and `row`. Counts the bytes against the statement.
    pub(crate) fn write(
        &mut self,
        keys: &[Value],
        seq: u64,
        row: &[Value],
        written: &Cell<u64>,
        cap: u64,
    ) -> Result<()> {
        let writer = self
            .writer
            .as_mut()
            .ok_or_else(|| internal("write after read"))?;
        let mut bytes = 0u64;
        encode_values(writer, keys, &mut bytes).map_err(io_error)?;
        writer.write_all(&seq.to_le_bytes()).map_err(io_error)?;
        bytes += 8;
        encode_values(writer, row, &mut bytes).map_err(io_error)?;
        let total = written.get().saturating_add(bytes);
        if total > cap {
            return Err(spill_limit());
        }
        written.set(total);
        self.bytes += bytes;
        Ok(())
    }

    /// Ends writing; later calls to [`SpillFile::read`] start at the first record.
    pub(crate) fn rewind(&mut self) -> Result<()> {
        let writer = self.writer.take().ok_or_else(|| internal("rewind twice"))?;
        let mut file = writer.into_inner().map_err(|e| io_error(e.into_error()))?;
        file.seek(SeekFrom::Start(0)).map_err(io_error)?;
        self.reader = Some(BufReader::with_capacity(self.buffer, file));
        Ok(())
    }

    /// Starts reading again from the first record.
    pub(crate) fn rewind_reader(&mut self) -> Result<()> {
        let reader = self
            .reader
            .as_mut()
            .ok_or_else(|| internal("rewind before write ends"))?;
        reader.seek(SeekFrom::Start(0)).map_err(io_error)?;
        Ok(())
    }

    /// The next record, or `None` after the last.
    pub(crate) fn read(&mut self) -> Result<Option<Record>> {
        let reader = self
            .reader
            .as_mut()
            .ok_or_else(|| internal("read before rewind"))?;
        let Some(keys) = decode_values(reader)? else {
            return Ok(None);
        };
        let mut seq = [0u8; 8];
        reader.read_exact(&mut seq).map_err(io_error)?;
        let row = decode_values(reader)?.ok_or_else(|| internal("truncated record"))?;
        Ok(Some(Record {
            keys,
            seq: u64::from_le_bytes(seq),
            row,
        }))
    }
}

fn internal(what: &str) -> Error {
    Error::new(ErrorKind::Engine, format!("temporary file: {what}"))
}

/// One spilled row: its sort keys, its position, its values.
pub(crate) struct Record {
    pub(crate) keys: Vec<Value>,
    pub(crate) seq: u64,
    pub(crate) row: Vec<Value>,
}

fn encode_values(out: &mut impl Write, values: &[Value], bytes: &mut u64) -> io::Result<()> {
    let count = u32::try_from(values.len())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "row too wide"))?;
    out.write_all(&count.to_le_bytes())?;
    *bytes += 4;
    for value in values {
        let (tag, fixed): (u8, [u8; 8]) = match value {
            Value::Null => (0, [0; 8]),
            Value::Boolean(v) => (1, u64::from(*v).to_le_bytes()),
            Value::Int8(v) => (2, i64::from(*v).to_le_bytes()),
            Value::Int16(v) => (3, i64::from(*v).to_le_bytes()),
            Value::Int32(v) => (4, i64::from(*v).to_le_bytes()),
            Value::Int64(v) => (5, v.to_le_bytes()),
            Value::UInt64(v) => (6, v.to_le_bytes()),
            Value::Float32(v) => (7, u64::from(v.to_bits()).to_le_bytes()),
            Value::Float64(v) => (8, v.to_bits().to_le_bytes()),
            Value::Text(v) => (9, (v.len() as u64).to_le_bytes()),
            Value::Blob(v) => (10, (v.len() as u64).to_le_bytes()),
        };
        out.write_all(&[tag])?;
        *bytes += 1;
        if tag != 0 {
            out.write_all(&fixed)?;
            *bytes += 8;
        }
        match value {
            Value::Text(v) => {
                out.write_all(v.as_bytes())?;
                *bytes += v.len() as u64;
            }
            Value::Blob(v) => {
                out.write_all(v)?;
                *bytes += v.len() as u64;
            }
            _ => {}
        }
    }
    Ok(())
}

/// The values of one record, or `None` at a clean end of file.
fn decode_values(input: &mut impl Read) -> Result<Option<Vec<Value>>> {
    let mut count = [0u8; 4];
    match input.read_exact(&mut count) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(io_error(error)),
    }
    let count = u32::from_le_bytes(count) as usize;
    let mut values = Vec::new();
    values
        .try_reserve(count)
        .map_err(|_| internal("bad record"))?;
    for _ in 0..count {
        let mut tag = [0u8; 1];
        input.read_exact(&mut tag).map_err(io_error)?;
        if tag[0] == 0 {
            values.push(Value::Null);
            continue;
        }
        let mut fixed = [0u8; 8];
        input.read_exact(&mut fixed).map_err(io_error)?;
        let word = u64::from_le_bytes(fixed);
        let signed = i64::from_le_bytes(fixed);
        let narrow = |what| internal(what);
        values.push(match tag[0] {
            1 => Value::Boolean(word != 0),
            2 => Value::Int8(i8::try_from(signed).map_err(|_| narrow("bad INT8"))?),
            3 => Value::Int16(i16::try_from(signed).map_err(|_| narrow("bad INT16"))?),
            4 => Value::Int32(i32::try_from(signed).map_err(|_| narrow("bad INT32"))?),
            5 => Value::Int64(signed),
            6 => Value::UInt64(word),
            7 => Value::Float32(f32::from_bits(
                u32::try_from(word).map_err(|_| narrow("bad REAL"))?,
            )),
            8 => Value::Float64(f64::from_bits(word)),
            9 | 10 => {
                let len = usize::try_from(word).map_err(|_| narrow("bad length"))?;
                let mut bytes = Vec::new();
                bytes
                    .try_reserve_exact(len)
                    .map_err(|_| narrow("bad length"))?;
                bytes.resize(len, 0);
                input.read_exact(&mut bytes).map_err(io_error)?;
                if tag[0] == 9 {
                    Value::Text(String::from_utf8(bytes).map_err(|_| narrow("bad TEXT"))?)
                } else {
                    Value::Blob(bytes)
                }
            }
            _ => return Err(internal("bad value tag")),
        });
    }
    Ok(Some(values))
}

/// Rows held for sorting, in memory up to the statement's spill threshold and in sorted runs on
/// disk beyond it. `order` compares two rows' keys; ties keep the order rows arrived in.
pub(crate) struct Sorter<O> {
    order: O,
    rows: Vec<Record>,
    held: usize,
    runs: Vec<SpillFile>,
    seq: u64,
}

impl<O: Fn(&[Value], &[Value]) -> Ordering> Sorter<O> {
    pub(crate) fn new(order: O) -> Self {
        Self {
            order,
            rows: Vec::new(),
            held: 0,
            runs: Vec::new(),
            seq: 0,
        }
    }

    /// Holds one row with its keys, writing the held rows to a run first when they reach the
    /// statement's spill threshold.
    pub(crate) fn push(
        &mut self,
        keys: Vec<Value>,
        row: Vec<Value>,
        ctx: &ExecContext<'_>,
    ) -> Result<()> {
        let cost = run::row_cost(row.len(), row.iter().map(Value::as_ref))?
            .checked_add(run::row_cost(keys.len(), keys.iter().map(Value::as_ref))?)
            .ok_or_else(super::context::memory_limit)?;
        // The runs' buffers count toward the threshold, up to half of it: the sort with its
        // runs holds no more than the threshold other operators plan around, unless the
        // threshold is so small that [`MIN_RUNS`] buffers take more than half of it.
        let buffers = (self.runs.len() * run_buffer(ctx)).min(sort_room(ctx) / 2);
        let over = self.held.saturating_add(buffers).saturating_add(cost) > ctx.spill_at
            || !ctx.meter.fits(cost);
        if over && !self.rows.is_empty() && enabled(ctx) {
            self.spill(ctx)?;
        }
        ctx.meter.charge(cost)?;
        self.held += cost;
        self.rows
            .try_reserve(1)
            .map_err(|_| super::context::memory_limit())?;
        self.rows.push(Record {
            keys,
            seq: self.seq,
            row,
        });
        self.seq += 1;
        Ok(())
    }

    fn sort_held(&mut self) {
        let order = &self.order;
        self.rows
            .sort_by(|a, b| order(&a.keys, &b.keys).then(a.seq.cmp(&b.seq)));
    }

    /// Writes the held rows, sorted, to a new run and releases their memory. Each run keeps a
    /// reader of [`run_buffer`] bytes and an open file until the sort ends, so its buffer is
    /// charged to the statement and counts toward the threshold, and runs are merged before
    /// there would be more than [`FAN_IN`] of them or their buffers would take more than half
    /// the threshold: thousands of runs once held far more memory than the limit.
    fn spill(&mut self, ctx: &ExecContext<'_>) -> Result<()> {
        if !self.runs.is_empty() && too_many_runs(self.runs.len() + 1, ctx) {
            self.compact(ctx)?;
        }
        self.sort_held();
        let buffer = run_buffer(ctx);
        let mut file = SpillFile::with_buffer(ctx, buffer)?;
        for record in &self.rows {
            ctx.cancel.tick()?;
            file.write(
                &record.keys,
                record.seq,
                &record.row,
                &ctx.spilled,
                ctx.spill_cap,
            )?;
        }
        file.rewind()?;
        self.rows.clear();
        self.rows.shrink_to_fit();
        ctx.meter.release(self.held);
        self.held = 0;
        ctx.meter.charge(buffer)?;
        self.runs.push(file);
        Ok(())
    }

    /// Merges runs into one, freeing the buffers of all but one: the newest runs, back to the
    /// first that is more than twice the size of those after it, so a long sort merges each row
    /// a few times rather than once per merge. If that would leave too many runs, all of them.
    fn compact(&mut self, ctx: &ExecContext<'_>) -> Result<()> {
        let mut start = self.runs.len().saturating_sub(2);
        let mut newer: u64 = self.runs[start..].iter().map(|run| run.bytes).sum();
        while start > 0 && self.runs[start - 1].bytes <= newer.saturating_mul(2) {
            start -= 1;
            newer += self.runs[start].bytes;
        }
        if too_many_runs(start + 2, ctx) {
            start = 0;
        }
        let group: Vec<SpillFile> = self.runs.drain(start..).collect();
        let freed: usize = group.iter().map(|run| run.buffer).sum();
        let merged_bytes: u64 = group.iter().map(|run| run.bytes).sum();
        let buffer = run_buffer(ctx);
        let mut merged = SpillFile::with_buffer(ctx, buffer)?;
        let _ = merge(&self.order, group, Vec::new(), ctx, &mut |record| {
            merged.write(
                &record.keys,
                record.seq,
                &record.row,
                &ctx.spilled,
                ctx.spill_cap,
            )?;
            Ok(ControlFlow::Continue(()))
        })?;
        merged.rewind()?;
        self.runs.push(merged);
        // The merged files are deleted: the disk holds the same bytes as before the merge.
        ctx.spilled
            .set(ctx.spilled.get().saturating_sub(merged_bytes));
        ctx.meter.release(freed);
        ctx.meter.charge(buffer)
    }

    /// Passes every row to `emit` in order, until it stops.
    pub(crate) fn finish(
        mut self,
        ctx: &ExecContext<'_>,
        emit: &mut dyn FnMut(&[Value]) -> Result<ControlFlow>,
    ) -> Result<ControlFlow> {
        self.sort_held();
        if self.runs.is_empty() {
            for record in &self.rows {
                ctx.cancel.tick()?;
                if emit(&record.row)?.is_break() {
                    return Ok(ControlFlow::Break(()));
                }
            }
            return Ok(ControlFlow::Continue(()));
        }
        // Too many runs for one merge: merge groups into longer runs first.
        while self.runs.len() > FAN_IN {
            let group: Vec<SpillFile> = self.runs.drain(..FAN_IN).collect();
            let mut merged = SpillFile::create(ctx)?;
            let _ = merge(&self.order, group, Vec::new(), ctx, &mut |record| {
                merged.write(
                    &record.keys,
                    record.seq,
                    &record.row,
                    &ctx.spilled,
                    ctx.spill_cap,
                )?;
                Ok(ControlFlow::Continue(()))
            })?;
            merged.rewind()?;
            self.runs.push(merged);
        }
        let runs = std::mem::take(&mut self.runs);
        let rows = std::mem::take(&mut self.rows);
        merge(&self.order, runs, rows, ctx, &mut |record| {
            emit(&record.row)
        })
    }
}

type ControlFlow = std::ops::ControlFlow<()>;

/// What a sort sizes its runs' buffers by: the spill threshold, or the budget when that is
/// smaller.
fn sort_room(ctx: &ExecContext<'_>) -> usize {
    ctx.spill_at.min(ctx.meter.budget())
}

/// The buffer of a sort's run: a sixteenth of [`sort_room`], between 4 KiB and [`BUFFER`].
fn run_buffer(ctx: &ExecContext<'_>) -> usize {
    (sort_room(ctx) / 16).clamp(4 << 10, BUFFER)
}

/// Runs a sort may always keep, however small its threshold, so merges stay few.
const MIN_RUNS: usize = 8;

/// Whether `runs` sorted runs, with their buffers, are more than a sort may keep: more than
/// [`FAN_IN`], or buffers over half the threshold, but always [`MIN_RUNS`].
fn too_many_runs(runs: usize, ctx: &ExecContext<'_>) -> bool {
    runs > FAN_IN || (runs > MIN_RUNS && runs.saturating_mul(run_buffer(ctx)) > sort_room(ctx) / 2)
}

/// The current first record of one merge input.
struct Head<'o, O> {
    record: Record,
    source: usize,
    order: &'o O,
}

impl<O: Fn(&[Value], &[Value]) -> Ordering> Head<'_, O> {
    fn compare(&self, other: &Self) -> Ordering {
        (self.order)(&self.record.keys, &other.record.keys)
            .then(self.record.seq.cmp(&other.record.seq))
    }
}

impl<O: Fn(&[Value], &[Value]) -> Ordering> PartialEq for Head<'_, O> {
    fn eq(&self, other: &Self) -> bool {
        self.compare(other) == Ordering::Equal
    }
}

impl<O: Fn(&[Value], &[Value]) -> Ordering> Eq for Head<'_, O> {}

impl<O: Fn(&[Value], &[Value]) -> Ordering> PartialOrd for Head<'_, O> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<O: Fn(&[Value], &[Value]) -> Ordering> Ord for Head<'_, O> {
    // Reversed: `BinaryHeap` is a max-heap and the merge takes the smallest first.
    fn cmp(&self, other: &Self) -> Ordering {
        other.compare(self)
    }
}

/// Merges sorted `runs` and the sorted in-memory `rows` into `emit`.
fn merge<O: Fn(&[Value], &[Value]) -> Ordering>(
    order: &O,
    mut runs: Vec<SpillFile>,
    rows: Vec<Record>,
    ctx: &ExecContext<'_>,
    emit: &mut dyn FnMut(Record) -> Result<ControlFlow>,
) -> Result<ControlFlow> {
    let memory = runs.len();
    let mut rows = rows.into_iter();
    let mut heap = BinaryHeap::with_capacity(runs.len() + 1);
    for (source, run) in runs.iter_mut().enumerate() {
        if let Some(record) = run.read()? {
            heap.push(Head {
                record,
                source,
                order,
            });
        }
    }
    if let Some(record) = rows.next() {
        heap.push(Head {
            record,
            source: memory,
            order,
        });
    }
    while let Some(Head { record, source, .. }) = heap.pop() {
        ctx.cancel.tick()?;
        let next = if source == memory {
            rows.next()
        } else {
            runs[source].read()?
        };
        if let Some(record) = next {
            heap.push(Head {
                record,
                source,
                order,
            });
        }
        if emit(record)?.is_break() {
            return Ok(ControlFlow::Break(()));
        }
    }
    Ok(ControlFlow::Continue(()))
}

/// Rows spread over [`PARTITIONS`] temporary files by the hash of their join key, for a hash
/// join whose build side outgrows memory. Each file keeps the order rows were written in.
pub(crate) struct Partitions {
    files: Vec<SpillFile>,
    seed: u64,
}

/// Files one partitioning pass writes.
pub(crate) const PARTITIONS: usize = 16;

impl Partitions {
    pub(crate) fn new(ctx: &ExecContext<'_>, seed: u64) -> Result<Self> {
        let mut files = Vec::with_capacity(PARTITIONS);
        for _ in 0..PARTITIONS {
            files.push(SpillFile::create(ctx)?);
        }
        Ok(Self { files, seed })
    }

    /// Writes `row` at position `seq` to the partition of `key`, an encoded join key.
    pub(crate) fn write(
        &mut self,
        key: &[u8],
        seq: u64,
        row: &[Value],
        ctx: &ExecContext<'_>,
    ) -> Result<()> {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::hash::DefaultHasher::new();
        self.seed.hash(&mut hasher);
        key.hash(&mut hasher);
        let part = (hasher.finish() % PARTITIONS as u64) as usize;
        self.files[part].write(&[], seq, row, &ctx.spilled, ctx.spill_cap)
    }

    /// Ends writing and hands over the files, in partition order.
    pub(crate) fn finish(mut self) -> Result<Vec<SpillFile>> {
        for file in &mut self.files {
            file.rewind()?;
        }
        Ok(self.files)
    }
}

/// The order of keys made of `UInt64` positions, such as (left row, output row of that left row).
pub(crate) fn position_order(a: &[Value], b: &[Value]) -> Ordering {
    for (x, y) in a.iter().zip(b) {
        let order = match (x, y) {
            (Value::UInt64(x), Value::UInt64(y)) => x.cmp(y),
            _ => Ordering::Equal,
        };
        if order.is_ne() {
            return order;
        }
    }
    Ordering::Equal
}
