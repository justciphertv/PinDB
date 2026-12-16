// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Persistence-barrier physics (Phase 12H). Measures, with plain files and no PinDB code, what a
//! commit's barriers cost under each candidate ordering, so a design can be rejected before it is
//! built. Every mode appends a `batch`-byte record to a `wal` file and, except `wal_only`,
//! persists a journal write to a second file:
//!
//! * `wal_only`: append + sync the WAL. One barrier; the lower bound (design A).
//! * `seq`: append + sync the WAL, then overwrite an 8 KiB journal slot + sync. Today's order.
//! * `seq_wt`: as `seq`, but the slot is written through a write-through handle instead of a
//!   separate sync (today's `windows-direct-journal` shape, design D).
//! * `par`: the WAL append + sync and the slot write + sync run concurrently on two threads.
//! * `par_mirror`: as `par`, but the journal write is a full `batch`-byte copy of the record
//!   (the mirrored-commit candidate, which needs the batch itself in the second file).
//! * `par_mirror_wt`: `par_mirror` with the copy written through a write-through handle.
//!
//! Output CSV: `mode,batch,ops,p50_us,p95_us,p99_us,max_us,mean_us`. `PINPROFILE_OPS` sets the
//! operation count (default 1000) and `PINPROFILE_BATCH` the record size (default 16384).

use std::{
    env,
    fs::{File, OpenOptions},
    io::{Seek, SeekFrom, Write},
    path::Path,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use crate::fixture::BenchResult;

const SLOT: usize = 8192;

fn write_through(path: &Path) -> BenchResult<File> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(false);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_WRITE_THROUGH: u32 = 0x8000_0000;
        options.custom_flags(FILE_FLAG_WRITE_THROUGH);
    }
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        const O_DSYNC: i32 = 0o10000;
        options.custom_flags(O_DSYNC);
    }
    Ok(options.open(path)?)
}

fn plain(path: &Path) -> BenchResult<File> {
    Ok(OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?)
}

/// Overwrites one of two fixed slots (alternating) and optionally syncs.
fn put_slot(file: &mut File, op: u64, bytes: &[u8], sync: bool) -> std::io::Result<()> {
    file.seek(SeekFrom::Start((op % 2) * bytes.len() as u64))?;
    file.write_all(bytes)?;
    if sync {
        file.sync_data()?;
    }
    Ok(())
}

fn append(file: &mut File, bytes: &[u8]) -> std::io::Result<()> {
    file.write_all(bytes)?;
    file.sync_data()
}

type Job = Box<dyn FnOnce() -> std::io::Result<()> + Send>;

pub fn run(scratch: &Path) -> BenchResult<()> {
    let ops: u64 = env::var("PINPROFILE_OPS").map_or(Ok(1000), |v| v.parse())?;
    let batch: usize = env::var("PINPROFILE_BATCH").map_or(Ok(16384), |v| v.parse())?;
    let only = env::var("PINPROFILE_MODES").ok();
    let record = vec![0x5a_u8; batch];
    let slot = vec![0xa5_u8; SLOT];

    // A persistent helper thread, so `par*` modes do not pay thread creation per op.
    let (jobs, inbox) = mpsc::channel::<Job>();
    let (done_tx, done) = mpsc::channel::<std::io::Result<()>>();
    let helper = thread::spawn(move || {
        for job in inbox {
            if done_tx.send(job()).is_err() {
                break;
            }
        }
    });

    println!("mode,batch,ops,p50_us,p95_us,p99_us,max_us,mean_us");
    for mode in [
        "wal_only",
        "seq",
        "seq_wt",
        "par",
        "par_mirror",
        "par_mirror_wt",
    ] {
        if only
            .as_deref()
            .is_some_and(|o| !o.split(',').any(|m| m == mode))
        {
            continue;
        }
        let dir = scratch.join(mode);
        std::fs::create_dir(&dir)?;
        let mut wal = plain(&dir.join("wal"))?;
        let journal_path = dir.join("journal");
        // Reserve journal space first so slot writes never extend the file.
        {
            let mut j = plain(&journal_path)?;
            j.write_all(&vec![0; 2 * batch.max(SLOT)])?;
            j.sync_all()?;
        }
        let wt = mode.ends_with("_wt");
        let journal = if wt {
            write_through(&journal_path)?
        } else {
            plain(&journal_path)?
        };
        let mut journal = Some(journal);
        let mut samples = Vec::with_capacity(ops as usize);
        for op in 0..ops + 20 {
            let start = Instant::now();
            match mode {
                "wal_only" => append(&mut wal, &record)?,
                "seq" | "seq_wt" => {
                    append(&mut wal, &record)?;
                    put_slot(journal.as_mut().unwrap(), op, &slot, !wt)?;
                }
                _ => {
                    let mut j = journal.take().unwrap();
                    let bytes = if mode == "par" {
                        slot.clone()
                    } else {
                        record.clone()
                    };
                    let (back_tx, back) = mpsc::channel();
                    jobs.send(Box::new(move || {
                        let r = put_slot(&mut j, op, &bytes, !wt);
                        let _ = back_tx.send(j);
                        r
                    }))?;
                    let local = append(&mut wal, &record);
                    let remote = done.recv()?;
                    journal = Some(back.recv()?);
                    local?;
                    remote?;
                }
            }
            if op >= 20 {
                samples.push(start.elapsed());
            }
        }
        samples.sort();
        let us = |d: Duration| d.as_secs_f64() * 1e6;
        let at = |q: f64| us(samples[((samples.len() - 1) as f64 * q) as usize]);
        let mean = samples.iter().map(|d| us(*d)).sum::<f64>() / samples.len() as f64;
        println!(
            "{mode},{batch},{ops},{:.1},{:.1},{:.1},{:.1},{mean:.1}",
            at(0.5),
            at(0.95),
            at(0.99),
            us(*samples.last().unwrap()),
        );
    }
    drop(jobs);
    let _ = helper.join();
    Ok(())
}
