// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Commit-latency and flush-physics measurements on plain files (no PinDB engine code).
//!
//! Every mode appends the same self-contained, checksummed record (`format::encode_record`) so
//! encoding and CRC cost are identical; only the persistence sequence differs:
//!
//! * `cur_two_flush`: append (file grows) + `sync_all`, then an 8 KiB journal slot + `sync_all`.
//!   Today's sequence.
//! * `cur_two_flush_data`: as above with `sync_data` (isolates metadata flushing).
//! * `tuned_two_flush`: preallocated WAL, 4 KiB-aligned positional write, `sync_data`; 4 KiB
//!   journal slot, `sync_data` (candidate A).
//! * `tuned_direct_journal`: tuned WAL flush, then a write-through journal slot, no second flush.
//! * `single_flush`: the record is the commit; preallocated, aligned, one `sync_data` (candidate B).
//! * `single_write_through`: the record is written through a write-through handle; no flush call.
//! * `single_anchor_lag16`: `single_flush` plus an anchor slot written and flushed by a background
//!   thread every 16 commits, off the acknowledgment path.
//! * `single_anchor_pipelined`: the acknowledgment of commit n waits for its own record flush and
//!   for the anchor of commit n-1, flushed concurrently (detection window: the newest commit).
//!
//! Output is CSV, one row per (round, mode, writer count), then `median` rows across rounds.
//! Rounds alternate the mode order. `PINPROFILE_OPS` (single writer commits, default 2000),
//! `PINPROFILE_GROUP_OPS` (total commits in group runs, default 2048), `PINPROFILE_ROUNDS`
//! (3), `PINPROFILE_PAYLOAD` (16384), `PINPROFILE_WRITERS` (`1,4,16,64`), `PINPROFILE_MODES`
//! (comma filter) and `PINPROFILE_DEVICE` (label, default `unlabeled`).

use std::{
    env,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    thread,
    time::Instant,
};

use super::format::{
    Anchor, Base, Chain, Frames, Identity, align_up, encode_anchor, encode_file_header,
    encode_record,
};
use crate::fixture::BenchResult;

const ALIGN: usize = 4096;
const WARMUP: usize = 20;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    CurTwoFlush,
    CurTwoFlushData,
    TunedTwoFlush,
    TunedDirectJournal,
    SingleFlush,
    SingleWriteThrough,
    SingleAnchorLag16,
    SingleAnchorPipelined,
}

impl Mode {
    const SINGLE: [Mode; 8] = [
        Mode::CurTwoFlush,
        Mode::CurTwoFlushData,
        Mode::TunedTwoFlush,
        Mode::TunedDirectJournal,
        Mode::SingleFlush,
        Mode::SingleWriteThrough,
        Mode::SingleAnchorLag16,
        Mode::SingleAnchorPipelined,
    ];
    const GROUP: [Mode; 6] = [
        Mode::CurTwoFlush,
        Mode::TunedTwoFlush,
        Mode::TunedDirectJournal,
        Mode::SingleFlush,
        Mode::SingleAnchorLag16,
        Mode::SingleAnchorPipelined,
    ];

    fn name(self) -> &'static str {
        match self {
            Mode::CurTwoFlush => "cur_two_flush",
            Mode::CurTwoFlushData => "cur_two_flush_data",
            Mode::TunedTwoFlush => "tuned_two_flush",
            Mode::TunedDirectJournal => "tuned_direct_journal",
            Mode::SingleFlush => "single_flush",
            Mode::SingleWriteThrough => "single_write_through",
            Mode::SingleAnchorLag16 => "single_anchor_lag16",
            Mode::SingleAnchorPipelined => "single_anchor_pipelined",
        }
    }

    fn tuned(self) -> bool {
        !matches!(self, Mode::CurTwoFlush | Mode::CurTwoFlushData)
    }
}

#[derive(Default)]
struct Io {
    flushes: AtomicU64,
    writes: AtomicU64,
    bytes: AtomicU64,
}

impl Io {
    fn write(&self, file: &File, bytes: &[u8], at: u64) -> io::Result<()> {
        self.writes.fetch_add(1, Ordering::Relaxed);
        self.bytes.fetch_add(bytes.len() as u64, Ordering::Relaxed);
        pwrite(file, bytes, at)
    }

    fn flush(&self, file: &File, data_only: bool) -> io::Result<()> {
        self.flushes.fetch_add(1, Ordering::Relaxed);
        if data_only {
            file.sync_data()
        } else {
            file.sync_all()
        }
    }
}

fn pwrite(file: &File, bytes: &[u8], at: u64) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileExt;
        let mut done = 0;
        while done < bytes.len() {
            done += file.seek_write(&bytes[done..], at + done as u64)?;
        }
        Ok(())
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::FileExt;
        file.write_all_at(bytes, at)
    }
}

fn open(path: &Path, write_through: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    if write_through {
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            options.custom_flags(0x8000_0000); // FILE_FLAG_WRITE_THROUGH
        }
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(0o10000); // O_DSYNC
        }
    }
    options.open(path)
}

fn preallocate(file: &mut File, len: usize) -> io::Result<()> {
    let zeros = vec![0_u8; 1 << 20];
    let mut left = len;
    while left > 0 {
        let n = left.min(zeros.len());
        file.write_all(&zeros[..n])?;
        left -= n;
    }
    file.sync_all()
}

type Job = Box<dyn FnOnce() -> io::Result<()> + Send>;

struct Helper {
    jobs: Option<mpsc::Sender<Job>>,
    done: mpsc::Receiver<io::Result<()>>,
    thread: Option<thread::JoinHandle<()>>,
    outstanding: usize,
}

impl Helper {
    fn new() -> Self {
        let (jobs, inbox) = mpsc::channel::<Job>();
        let (done_tx, done) = mpsc::channel();
        let thread = thread::spawn(move || {
            for job in inbox {
                if done_tx.send(job()).is_err() {
                    break;
                }
            }
        });
        Self {
            jobs: Some(jobs),
            done,
            thread: Some(thread),
            outstanding: 0,
        }
    }

    fn submit(&mut self, job: Job) {
        self.outstanding += 1;
        let _ = self.jobs.as_ref().unwrap().send(job);
    }

    fn wait_all(&mut self) -> io::Result<()> {
        while self.outstanding > 0 {
            self.outstanding -= 1;
            self.done
                .recv()
                .map_err(|e| io::Error::other(e.to_string()))??;
        }
        Ok(())
    }
}

impl Drop for Helper {
    fn drop(&mut self) {
        self.jobs.take();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Log {
    mode: Mode,
    io: Arc<Io>,
    wal: Arc<File>,
    wal_wt: Option<Arc<File>>,
    journal: Arc<File>,
    anchor_file: Arc<File>,
    tail: u64,
    id: Identity,
    chain: Chain,
    last_crc: u32,
    last_seq: u64,
    payload: Vec<u8>,
    op: u64,
    helper: Option<Helper>,
    unanchored: u64,
    anchor_counter: u64,
    pending_anchor: Option<(u64, u32)>,
}

impl Log {
    fn create(mode: Mode, dir: &Path, capacity: usize, payload: usize) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let id = Identity {
            database_id: *b"commitproto-0001",
            epoch: 1,
        };
        let base = Base { seq: 1, lsn: 1 };
        let wal_path = dir.join("wal");
        let mut wal = open(&wal_path, false)?;
        let mut journal = open(&dir.join("journal"), false)?;
        preallocate(&mut journal, 3 * 8192)?;
        let mut anchor = open(&dir.join("anchor"), false)?;
        preallocate(&mut anchor, 2 * ALIGN)?;
        let io = Arc::new(Io::default());
        let header = encode_file_header(id, base);
        if mode.tuned() {
            preallocate(&mut wal, capacity)?;
            pwrite(&wal, &header, 0)?;
        } else {
            wal.write_all(&header)?;
        }
        wal.sync_all()?;
        let wal_wt = if matches!(mode, Mode::SingleWriteThrough) {
            Some(Arc::new(open(&wal_path, true)?))
        } else {
            None
        };
        let journal = if matches!(mode, Mode::TunedDirectJournal) {
            drop(journal);
            open(&dir.join("journal"), true)?
        } else {
            journal
        };
        let helper =
            matches!(mode, Mode::SingleAnchorLag16 | Mode::SingleAnchorPipelined).then(Helper::new);
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let payload = (0..payload)
            .map(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                (seed >> 24) as u8
            })
            .collect();
        Ok(Self {
            mode,
            io,
            wal: Arc::new(wal),
            wal_wt,
            journal: Arc::new(journal),
            anchor_file: Arc::new(anchor),
            tail: header.len() as u64,
            id,
            chain: Chain::start(base),
            last_crc: 0,
            last_seq: 0,
            payload,
            op: 0,
            helper,
            unanchored: 0,
            anchor_counter: 0,
            pending_anchor: None,
        })
    }

    fn anchor_job(&mut self, seq: u64, crc: u32) -> Job {
        self.anchor_counter += 1;
        let (slot, bytes) = encode_anchor(
            self.id,
            Anchor {
                seq,
                body_crc: crc,
                counter: self.anchor_counter,
            },
        );
        let mut padded = vec![0_u8; ALIGN];
        padded[..bytes.len()].copy_from_slice(&bytes);
        let (io, file) = (Arc::clone(&self.io), Arc::clone(&self.anchor_file));
        let at = (slot / 512 % 2 * ALIGN) as u64;
        Box::new(move || {
            io.write(&file, &padded, at)?;
            io.flush(&file, true)
        })
    }

    /// Persists `n` commit records with one group's worth of I/O and returns when the group may
    /// be acknowledged.
    fn commit_batch(&mut self, n: usize) -> io::Result<()> {
        let mut bytes = Vec::new();
        for _ in 0..n {
            let frames = [(self.op + 1, self.payload.as_slice())];
            bytes.extend(encode_record(self.id, &mut self.chain, &Frames(&frames)));
            self.op += 1;
        }
        self.last_seq = self.chain.next_seq - 1;
        self.last_crc = self.chain.prev_crc;
        let tuned = self.mode.tuned();
        if tuned {
            bytes.resize(align_up(bytes.len()).div_ceil(ALIGN) * ALIGN, 0);
        }
        let io = Arc::clone(&self.io);
        match self.mode {
            Mode::CurTwoFlush | Mode::CurTwoFlushData => {
                let data = self.mode == Mode::CurTwoFlushData;
                io.write(&self.wal, &bytes, self.tail)?;
                io.flush(&self.wal, data)?;
                let mut slot = vec![0_u8; 8192];
                slot[..8].copy_from_slice(&self.op.to_le_bytes());
                io.write(&self.journal, &slot, (self.op % 2) * 8192)?;
                io.flush(&self.journal, data)?;
            }
            Mode::TunedTwoFlush => {
                io.write(&self.wal, &bytes, self.tail)?;
                io.flush(&self.wal, true)?;
                let mut slot = vec![0_u8; ALIGN];
                slot[..8].copy_from_slice(&self.op.to_le_bytes());
                io.write(&self.journal, &slot, (self.op % 2) * ALIGN as u64)?;
                io.flush(&self.journal, true)?;
            }
            Mode::TunedDirectJournal => {
                io.write(&self.wal, &bytes, self.tail)?;
                io.flush(&self.wal, true)?;
                let mut slot = vec![0_u8; ALIGN];
                slot[..8].copy_from_slice(&self.op.to_le_bytes());
                io.write(&self.journal, &slot, (self.op % 2) * ALIGN as u64)?;
            }
            Mode::SingleFlush | Mode::SingleAnchorLag16 => {
                io.write(&self.wal, &bytes, self.tail)?;
                io.flush(&self.wal, true)?;
                if self.mode == Mode::SingleAnchorLag16 {
                    self.unanchored += n as u64;
                    if self.unanchored >= 16 {
                        self.unanchored = 0;
                        let job = self.anchor_job(self.last_seq, self.last_crc);
                        self.helper.as_mut().unwrap().submit(job);
                    }
                }
            }
            Mode::SingleWriteThrough => {
                io.write(self.wal_wt.as_ref().unwrap(), &bytes, self.tail)?;
            }
            Mode::SingleAnchorPipelined => {
                if let Some((seq, crc)) = self.pending_anchor.take() {
                    let job = self.anchor_job(seq, crc);
                    self.helper.as_mut().unwrap().submit(job);
                }
                io.write(&self.wal, &bytes, self.tail)?;
                io.flush(&self.wal, true)?;
                self.helper.as_mut().unwrap().wait_all()?;
                self.pending_anchor = Some((self.last_seq, self.last_crc));
            }
        }
        self.tail += bytes.len() as u64;
        Ok(())
    }

    fn finish(&mut self) -> io::Result<()> {
        match self.helper.as_mut() {
            Some(h) => h.wait_all(),
            None => Ok(()),
        }
    }
}

#[derive(Clone)]
struct Row {
    mode: &'static str,
    writers: usize,
    commits: usize,
    flushes: f64,
    writes: f64,
    bytes: f64,
    p50: f64,
    p99: f64,
    p999: f64,
    max: f64,
    mean: f64,
    rate: f64,
}

fn percentile(sorted: &[u64], p: f64) -> f64 {
    let rank = ((sorted.len() as f64 * p).ceil() as usize).clamp(1, sorted.len());
    sorted[rank - 1] as f64 / 1000.0
}

fn summarize(mode: Mode, writers: usize, mut ns: Vec<u64>, io: &Io, wall: f64) -> Row {
    ns.sort_unstable();
    let commits = ns.len();
    let per = |v: &AtomicU64| {
        v.load(Ordering::Relaxed) as f64 / (commits + WARMUP * writers.min(1)) as f64
    };
    Row {
        mode: mode.name(),
        writers,
        commits,
        flushes: per(&io.flushes),
        writes: per(&io.writes),
        bytes: per(&io.bytes),
        p50: percentile(&ns, 0.50),
        p99: percentile(&ns, 0.99),
        p999: percentile(&ns, 0.999),
        max: *ns.last().unwrap() as f64 / 1000.0,
        mean: ns.iter().sum::<u64>() as f64 / commits as f64 / 1000.0,
        rate: commits as f64 / wall,
    }
}

fn capacity(commits: usize, payload: usize) -> usize {
    (commits + 2 * WARMUP + 64) * (payload + 4096 + ALIGN) + (1 << 20)
}

fn run_single(mode: Mode, dir: &Path, ops: usize, payload: usize) -> io::Result<Row> {
    let mut log = Log::create(mode, dir, capacity(ops, payload), payload)?;
    for _ in 0..WARMUP {
        log.commit_batch(1)?;
    }
    log.finish()?;
    let io = Arc::clone(&log.io);
    for c in [&io.flushes, &io.writes, &io.bytes] {
        c.store(0, Ordering::Relaxed);
    }
    let mut samples = Vec::with_capacity(ops);
    let wall = Instant::now();
    for _ in 0..ops {
        let start = Instant::now();
        log.commit_batch(1)?;
        samples.push(start.elapsed().as_nanos() as u64);
    }
    let wall = wall.elapsed().as_secs_f64();
    log.finish()?;
    // Counters were reset after warm-up, so normalise by the measured commits only.
    let mut row = summarize(mode, 1, samples, &io, wall);
    let scale = (ops + WARMUP) as f64 / ops as f64;
    row.flushes *= scale;
    row.writes *= scale;
    row.bytes *= scale;
    Ok(row)
}

fn run_group(
    mode: Mode,
    writers: usize,
    dir: &Path,
    total: usize,
    payload: usize,
) -> io::Result<Row> {
    let per_writer = (total / writers).max(1);
    let total = per_writer * writers;
    let mut log = Log::create(mode, dir, capacity(total + writers * 4, payload), payload)?;
    let io = Arc::clone(&log.io);
    let (submit, inbox) = mpsc::channel::<mpsc::Sender<()>>();
    let committer = thread::spawn(move || -> io::Result<Log> {
        let mut groups = 0_u64;
        while let Ok(first) = inbox.recv() {
            let mut batch = vec![first];
            while let Ok(next) = inbox.try_recv() {
                batch.push(next);
            }
            log.commit_batch(batch.len())?;
            groups += 1;
            for done in batch {
                let _ = done.send(());
            }
        }
        log.finish()?;
        let _ = groups;
        Ok(log)
    });
    let wall = Instant::now();
    let handles: Vec<_> = (0..writers)
        .map(|_| {
            let submit = submit.clone();
            thread::spawn(move || {
                let mut samples = Vec::with_capacity(per_writer);
                let (tx, rx) = mpsc::channel();
                for _ in 0..per_writer {
                    let start = Instant::now();
                    if submit.send(tx.clone()).is_err() || rx.recv().is_err() {
                        break;
                    }
                    samples.push(start.elapsed().as_nanos() as u64);
                }
                samples
            })
        })
        .collect();
    drop(submit);
    let mut samples = Vec::with_capacity(total);
    for h in handles {
        samples.extend(h.join().map_err(|_| io::Error::other("writer panicked"))?);
    }
    let wall = wall.elapsed().as_secs_f64();
    committer
        .join()
        .map_err(|_| io::Error::other("committer panicked"))??;
    let mut row = summarize(mode, writers, samples, &io, wall);
    let scale = (total + WARMUP) as f64 / total as f64;
    row.flushes *= scale;
    row.writes *= scale;
    row.bytes *= scale;
    Ok(row)
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn print(device: &str, payload: usize, round: &str, r: &Row) {
    println!(
        "{round},{device},{},{},{payload},{},{:.3},{:.3},{:.0},{:.1},{:.1},{:.1},{:.1},{:.1},{:.0}",
        r.mode,
        r.writers,
        r.commits,
        r.flushes,
        r.writes,
        r.bytes,
        r.p50,
        r.p99,
        r.p999,
        r.max,
        r.mean,
        r.rate
    );
}

fn env_or<T: std::str::FromStr>(name: &str, default: T) -> BenchResult<T>
where
    T::Err: std::error::Error + 'static,
{
    Ok(match env::var(name) {
        Ok(v) => v.parse()?,
        Err(_) => default,
    })
}

pub fn run(scratch: &Path) -> BenchResult<()> {
    let ops: usize = env_or("PINPROFILE_OPS", 2000)?;
    let group_ops: usize = env_or("PINPROFILE_GROUP_OPS", 2048)?;
    let rounds: usize = env_or("PINPROFILE_ROUNDS", 3)?;
    let payload: usize = env_or("PINPROFILE_PAYLOAD", 16384)?;
    let device = env::var("PINPROFILE_DEVICE").unwrap_or_else(|_| "unlabeled".into());
    let writers: Vec<usize> = env::var("PINPROFILE_WRITERS")
        .unwrap_or_else(|_| "1,4,16,64".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let filter = env::var("PINPROFILE_MODES").ok();
    let keep = |m: &Mode| {
        filter
            .as_deref()
            .is_none_or(|f| f.split(',').any(|x| x == m.name()))
    };
    let mut rows: Vec<Row> = Vec::new();
    println!(
        "round,device,mode,writers,payload,commits,flushes_per_commit,writes_per_commit,bytes_per_commit,p50_us,p99_us,p999_us,max_us,mean_us,commits_per_s"
    );
    for round in 1..=rounds {
        let mut cells: Vec<(Mode, usize)> = Vec::new();
        for &w in &writers {
            let modes: &[Mode] = if w == 1 { &Mode::SINGLE } else { &Mode::GROUP };
            cells.extend(modes.iter().copied().filter(keep).map(|m| (m, w)));
        }
        // Alternate the order of whole cells between rounds so no mode is always first.
        if round % 2 == 0 {
            cells.reverse();
        }
        for (mode, w) in cells {
            let dir: PathBuf = scratch.join(format!("{}-{w}", mode.name()));
            let row = if w == 1 {
                run_single(mode, &dir, ops, payload)?
            } else {
                run_group(mode, w, &dir, group_ops, payload)?
            };
            print(&device, payload, &round.to_string(), &row);
            rows.push(row);
            fs::remove_dir_all(&dir)?;
        }
    }
    let mut keys: Vec<(&'static str, usize)> = rows.iter().map(|r| (r.mode, r.writers)).collect();
    keys.sort_by_key(|k| (k.1, rows.iter().position(|r| (r.mode, r.writers) == *k)));
    keys.dedup();
    for (mode, w) in keys {
        let group: Vec<&Row> = rows
            .iter()
            .filter(|r| r.mode == mode && r.writers == w)
            .collect();
        let m = |f: fn(&Row) -> f64| median(group.iter().map(|r| f(r)).collect());
        let row = Row {
            mode,
            writers: w,
            commits: group[0].commits,
            flushes: m(|r| r.flushes),
            writes: m(|r| r.writes),
            bytes: m(|r| r.bytes),
            p50: m(|r| r.p50),
            p99: m(|r| r.p99),
            p999: m(|r| r.p999),
            max: m(|r| r.max),
            mean: m(|r| r.mean),
            rate: m(|r| r.rate),
        };
        print(&device, payload, "median", &row);
    }
    Ok(())
}
