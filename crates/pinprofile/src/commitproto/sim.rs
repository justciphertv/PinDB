// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Crash and fault simulator for the experimental single-flush record (`format.rs`).
//!
//! The simulator models a device the way the recovery argument needs: a write lands in a
//! volatile queue, a successful flush makes everything queued so far durable, and a crash may
//! keep any subset of the queue (at sector granularity) or tear a write at any byte. It models
//! an honest device plus torn and reordered writes. It does *not* model a device that
//! acknowledges a flush it did not perform; the nearest case is `drop_suffix` (bytes the device
//! lost after a flush), which is exactly where the independent anchor matters. Nothing here
//! establishes physical power-loss behavior.

use super::format::{
    Anchor, Base, Chain, Frames, HEADER_REGION, Identity, RecoverError, Recovered, SECTOR, Tail,
    encode_anchor, encode_file_header, encode_record, read_anchor, recover, repair_zero,
};

pub const CAPACITY: usize = 96 * 1024;

pub fn identity(epoch: u64) -> Identity {
    Identity {
        database_id: *b"pindb-sim-db-001",
        epoch,
    }
}

pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    pub fn bytes(&mut self, n: usize) -> Vec<u8> {
        (0..n).map(|_| (self.next() >> 24) as u8 | 1).collect()
    }
}

#[derive(Clone, Default)]
pub struct SimFile {
    pub durable: Vec<u8>,
    pub pending: Vec<(usize, Vec<u8>)>,
}

impl SimFile {
    fn zeroed(len: usize) -> Self {
        Self {
            durable: vec![0; len],
            pending: Vec::new(),
        }
    }

    fn write(&mut self, at: usize, bytes: &[u8]) {
        self.pending.push((at, bytes.to_vec()));
    }

    fn flush(&mut self) {
        for (at, bytes) in std::mem::take(&mut self.pending) {
            splice(&mut self.durable, at, &bytes);
        }
    }

    /// Durable bytes plus the first `n` queued writes fully applied.
    pub fn image_with(&self, n: usize) -> Vec<u8> {
        let mut image = self.durable.clone();
        for (at, bytes) in self.pending.iter().take(n) {
            splice(&mut image, *at, bytes);
        }
        image
    }
}

fn splice(image: &mut Vec<u8>, at: usize, bytes: &[u8]) {
    if image.len() < at + bytes.len() {
        image.resize(at + bytes.len(), 0);
    }
    image[at..at + bytes.len()].copy_from_slice(bytes);
}

#[derive(Debug, Eq, PartialEq)]
pub enum SimError {
    FlushFailed,
    Poisoned,
}

/// A writer that follows the single-flush protocol: write the record, one flush, acknowledge.
/// A lagged anchor is advanced by `background_anchor`, never on the acknowledgment path.
pub struct Writer {
    pub id: Identity,
    pub chain: Chain,
    pub tail: usize,
    pub wal: SimFile,
    pub anchor: SimFile,
    pub flushes: u64,
    pub fail_flush_at: Option<u64>,
    pub poisoned: bool,
    /// `(sequence, body crc)` of every acknowledged commit.
    pub acked: Vec<(u64, u32)>,
    anchor_counter: u64,
}

impl Writer {
    pub fn new(epoch: u64) -> Self {
        let id = identity(epoch);
        let base = Base { seq: 1, lsn: 1 };
        let mut wal = SimFile::zeroed(CAPACITY);
        splice(&mut wal.durable, 0, &encode_file_header(id, base));
        Self {
            id,
            chain: Chain::start(base),
            tail: HEADER_REGION,
            wal,
            anchor: SimFile::zeroed(2 * SECTOR),
            flushes: 0,
            fail_flush_at: None,
            poisoned: false,
            acked: Vec::new(),
            anchor_counter: 0,
        }
    }

    fn flush(&mut self, wal: bool) -> Result<(), SimError> {
        self.flushes += 1;
        if self.fail_flush_at == Some(self.flushes) {
            self.poisoned = true;
            return Err(SimError::FlushFailed);
        }
        if wal {
            self.wal.flush();
        } else {
            self.anchor.flush();
        }
        Ok(())
    }

    /// One durable commit: one write, one flush, then the acknowledgment (`Ok`).
    pub fn commit(&mut self, frames: &Frames<'_>) -> Result<u64, SimError> {
        if self.poisoned {
            return Err(SimError::Poisoned);
        }
        let mut next = self.chain;
        let record = encode_record(self.id, &mut next, frames);
        self.wal.write(self.tail, &record);
        self.flush(true)?;
        let seq = self.chain.next_seq;
        let crc = next.prev_crc;
        self.chain = next;
        self.tail += record.len();
        self.acked.push((seq, crc));
        Ok(seq)
    }

    /// Group commit: several records, one write, one flush; acknowledged together.
    pub fn commit_group(&mut self, group: &[Frames<'_>]) -> Result<(), SimError> {
        if self.poisoned {
            return Err(SimError::Poisoned);
        }
        let mut next = self.chain;
        let mut bytes = Vec::new();
        let mut meta = Vec::new();
        for frames in group {
            let seq = next.next_seq;
            bytes.extend(encode_record(self.id, &mut next, frames));
            meta.push((seq, next.prev_crc));
        }
        self.wal.write(self.tail, &bytes);
        self.flush(true)?;
        self.chain = next;
        self.tail += bytes.len();
        self.acked.extend(meta);
        Ok(())
    }

    /// Writes and flushes the anchor naming the newest acknowledged commit.
    pub fn background_anchor(&mut self) -> Result<(), SimError> {
        if self.poisoned {
            return Err(SimError::Poisoned);
        }
        let Some(&(seq, body_crc)) = self.acked.last() else {
            return Ok(());
        };
        self.anchor_counter += 1;
        let (slot, bytes) = encode_anchor(
            self.id,
            Anchor {
                seq,
                body_crc,
                counter: self.anchor_counter,
            },
        );
        self.anchor.write(slot, &bytes);
        self.flush(false)?;
        self.chain.anchor_seq = seq;
        Ok(())
    }
}

pub fn frames_of(rng: &mut Rng, size: usize) -> Vec<(u64, Vec<u8>)> {
    // One to three frames that together carry roughly `size` payload bytes.
    let n = 1 + (rng.next() % 3) as usize;
    (0..n)
        .map(|i| (rng.next() % 1000 + i as u64, rng.bytes((size / n).max(1))))
        .collect()
}

fn borrow(owned: &[(u64, Vec<u8>)]) -> Vec<(u64, &[u8])> {
    owned.iter().map(|(p, b)| (*p, b.as_slice())).collect()
}

pub fn commit_sizes(writer: &mut Writer, rng: &mut Rng, sizes: &[usize]) {
    for &size in sizes {
        let owned = frames_of(rng, size);
        writer.commit(&Frames(&borrow(&owned))).unwrap();
    }
}

/// Sizes chosen so content lengths fall just below, on and just above sector boundaries.
pub const SIZES: [usize; 7] = [20, 400, 1300, 36, 2600, 9, 1500];

#[derive(Default, Debug)]
pub struct Stats {
    pub suite: &'static str,
    pub cases: u64,
    pub accepted_exact: u64,
    pub rejected_incomplete: u64,
    pub detected_errors: u64,
    pub silent_losses: u64,
    pub max_silent_window: u64,
}

type Check = Result<Stats, String>;

fn seqs(r: &Recovered) -> Vec<u64> {
    r.commits.iter().map(|c| c.seq).collect()
}

/// Recovery must be a pure function of the image, and repair must not change what is accepted.
fn assert_stable(image: &[u8], id: Identity, what: &str) -> Result<(), String> {
    let first = recover(image, id, None).map_err(|e| format!("{what}: {e:?}"))?;
    let second = recover(image, id, None).map_err(|e| format!("{what}: {e:?}"))?;
    if first != second {
        return Err(format!("{what}: recovery is not deterministic"));
    }
    let mut repaired = image.to_vec();
    repair_zero(&mut repaired, &first);
    let third = recover(&repaired, id, None).map_err(|e| format!("{what}: after repair {e:?}"))?;
    if seqs(&first) != seqs(&third) || third.tail != Tail::Clean {
        return Err(format!(
            "{what}: repair changed the accepted set or left a tail"
        ));
    }
    let fourth = recover(&repaired, id, None).map_err(|e| format!("{what}: {e:?}"))?;
    if fourth != third {
        return Err(format!("{what}: repaired image recovers differently"));
    }
    Ok(())
}

/// Bytes of a valid record of an earlier generation of the same database, to use as stale fill.
fn stale_bytes(offset: usize, len: usize) -> Vec<u8> {
    let mut w = Writer::new(0);
    let mut rng = Rng(0x5eed);
    while w.tail < offset + len + SECTOR && w.tail < CAPACITY - 4096 {
        commit_sizes(&mut w, &mut rng, &[700]);
    }
    w.wal.durable[offset..offset + len].to_vec()
}

#[derive(Clone, Copy, Debug)]
pub enum Fill {
    Zero,
    Stale,
    Extend,
}

/// Cut or tear the newest record at every byte boundary; recovery must accept exactly the
/// complete commits.
pub fn truncation_sweep(fill: Fill) -> Check {
    let mut stats = Stats {
        suite: match fill {
            Fill::Zero => "truncate_every_byte_zero_fill",
            Fill::Stale => "truncate_every_byte_stale_fill",
            Fill::Extend => "truncate_every_byte_file_extended",
        },
        ..Stats::default()
    };
    let mut w = Writer::new(1);
    let mut rng = Rng(7);
    commit_sizes(&mut w, &mut rng, &SIZES);
    let full = w.wal.durable.clone();
    let id = w.id;
    let all = recover(&full, id, None).map_err(|e| format!("{e:?}"))?;
    for (k, commit) in all.commits.iter().enumerate() {
        let start = commit.offset;
        let len = commit.aligned_len();
        let stale = stale_bytes(start, len);
        for b in 0..=len {
            let mut image = full[..start].to_vec();
            image.extend_from_slice(&full[start..start + b]);
            match fill {
                Fill::Zero => image.resize(CAPACITY, 0),
                Fill::Stale => {
                    image.extend_from_slice(&stale[b..]);
                    image.resize(CAPACITY, 0);
                }
                Fill::Extend => {}
            }
            // Complete means the record's content bytes are all present and identical, which
            // can hold even when `b` is short of the content length (trailing zero bytes of
            // the trailer are indistinguishable from an untouched zero-filled file).
            let end = start + commit.content_len;
            let complete = image.len() >= end && image[start..end] == full[start..end];
            let want = k + usize::from(complete);
            let got =
                recover(&image, id, None).map_err(|e| format!("{fill:?} k={k} b={b}: {e:?}"))?;
            if seqs(&got) != (1..=want as u64).collect::<Vec<_>>() {
                return Err(format!(
                    "{fill:?} k={k} b={b}: accepted {} want {want}",
                    got.commits.len()
                ));
            }
            if !matches!(fill, Fill::Stale) {
                let want_tail = if b == 0 || complete {
                    Tail::Clean
                } else {
                    Tail::Torn
                };
                if got.tail != want_tail {
                    return Err(format!("{fill:?} k={k} b={b}: tail {:?}", got.tail));
                }
            }
            if b % 7 == 0 || b + 1 >= commit.content_len {
                assert_stable(&image, id, &format!("{fill:?} k={k} b={b}"))?;
            }
            stats.cases += 1;
            if complete {
                stats.accepted_exact += 1;
            } else {
                stats.rejected_incomplete += 1;
            }
        }
    }
    Ok(stats)
}

/// Any subset of the newest record's sectors may persist (reordered sector writes).
pub fn sector_subsets() -> Check {
    let mut stats = Stats {
        suite: "sector_subsets_reordered_tear",
        ..Stats::default()
    };
    let mut w = Writer::new(1);
    let mut rng = Rng(11);
    commit_sizes(&mut w, &mut rng, &SIZES);
    let full = w.wal.durable.clone();
    let id = w.id;
    let all = recover(&full, id, None).map_err(|e| format!("{e:?}"))?;
    for (k, commit) in all.commits.iter().enumerate() {
        let (start, len) = (commit.offset, commit.aligned_len());
        let sectors = len / SECTOR;
        let stale = stale_bytes(start, len);
        let all_mask = (1_u64 << sectors) - 1;
        let masks: Vec<u64> = if sectors <= 10 {
            (0..=all_mask).collect()
        } else {
            let mut m: Vec<u64> = (0..sectors).map(|s| all_mask & !(1_u64 << s)).collect();
            m.extend((0..2000).map(|_| rng.next() & all_mask));
            m
        };
        for mask in masks {
            for stale_fill in [false, true] {
                let mut image = full[..start].to_vec();
                image.resize(CAPACITY, 0);
                for s in 0..sectors {
                    let range = start + s * SECTOR..start + (s + 1) * SECTOR;
                    if mask >> s & 1 == 1 {
                        image[range.clone()].copy_from_slice(&full[range]);
                    } else if stale_fill {
                        image[range].copy_from_slice(&stale[s * SECTOR..(s + 1) * SECTOR]);
                    }
                }
                let complete = mask == all_mask;
                let want = k + usize::from(complete);
                let got =
                    recover(&image, id, None).map_err(|e| format!("k={k} mask={mask:b}: {e:?}"))?;
                if got.commits.len() != want {
                    return Err(format!(
                        "k={k} mask={mask:b} stale={stale_fill}: accepted {} want {want}",
                        got.commits.len()
                    ));
                }
                if mask % 5 == 0 {
                    assert_stable(&image, id, &format!("subset k={k} mask={mask:b}"))?;
                }
                stats.cases += 1;
                if complete {
                    stats.accepted_exact += 1;
                } else {
                    stats.rejected_incomplete += 1;
                }
            }
        }
    }
    Ok(stats)
}

/// Three records written with one write and one flush, cut at every byte: recovery accepts a
/// prefix of complete records, never part of a record.
pub fn group_truncation() -> Check {
    let mut stats = Stats {
        suite: "group_commit_truncate_every_byte",
        ..Stats::default()
    };
    let mut w = Writer::new(1);
    let mut rng = Rng(13);
    commit_sizes(&mut w, &mut rng, &[300, 900]);
    let before = w.wal.durable.clone();
    let start = w.tail;
    let owned: Vec<_> = [200_usize, 1100, 40]
        .iter()
        .map(|&s| frames_of(&mut rng, s))
        .collect();
    let refs: Vec<Vec<(u64, &[u8])>> = owned.iter().map(|o| borrow(o)).collect();
    let group: Vec<Frames<'_>> = refs.iter().map(|r| Frames(r)).collect();
    w.commit_group(&group).map_err(|e| format!("{e:?}"))?;
    let full = w.wal.durable.clone();
    let id = w.id;
    let all = recover(&full, id, None).map_err(|e| format!("{e:?}"))?;
    let group_commits = &all.commits[2..];
    for b in 0..=(w.tail - start) {
        let mut image = before.clone();
        image[start..start + b].copy_from_slice(&full[start..start + b]);
        // Complete records form a prefix: a later record cannot be whole if an earlier one is not.
        let complete = group_commits
            .iter()
            .take_while(|c| {
                let end = c.offset + c.content_len;
                image[c.offset..end] == full[c.offset..end]
            })
            .count();
        let got = recover(&image, id, None).map_err(|e| format!("b={b}: {e:?}"))?;
        if got.commits.len() != 2 + complete {
            return Err(format!(
                "group b={b}: accepted {} want {}",
                got.commits.len(),
                2 + complete
            ));
        }
        stats.cases += 1;
        stats.accepted_exact += complete as u64;
        stats.rejected_incomplete += 3 - complete as u64;
    }
    Ok(stats)
}

/// The device drops flushed suffix bytes. Without an anchor the loss is silent; with a lagged
/// anchor it is detected unless it stays inside the anchor window. The anchor is advanced in
/// the background every `lag` commits, after the acknowledgment.
pub fn drop_suffix(lag: u64, with_anchor: bool) -> Check {
    let mut stats = Stats {
        suite: if with_anchor {
            "drop_suffix_with_lagged_anchor"
        } else {
            "drop_suffix_no_anchor"
        },
        ..Stats::default()
    };
    let mut w = Writer::new(1);
    let mut rng = Rng(17);
    let id = w.id;
    // Crash states: after each acknowledgment and after each background anchor.
    let mut states: Vec<(usize, Vec<u8>, Vec<u8>)> = Vec::new();
    for i in 1..=40_usize {
        commit_sizes(&mut w, &mut rng, &[200 + (i % 5) * 300]);
        states.push((
            w.acked.len(),
            w.wal.durable.clone(),
            w.anchor.durable.clone(),
        ));
        if with_anchor && (i as u64).is_multiple_of(lag) {
            w.background_anchor().map_err(|e| format!("{e:?}"))?;
            states.push((
                w.acked.len(),
                w.wal.durable.clone(),
                w.anchor.durable.clone(),
            ));
        }
    }
    for (acked, wal, anchor_file) in states {
        let anchor = if with_anchor {
            read_anchor(&anchor_file, id)
        } else {
            None
        };
        let anchor_seq = anchor.map_or(0, |a| a.seq);
        stats.max_silent_window = stats.max_silent_window.max(acked as u64 - anchor_seq);
        let full = recover(&wal, id, None).map_err(|e| format!("{e:?}"))?;
        for j in 0..=acked {
            let mut image = wal.clone();
            if j > 0 {
                let from = full.commits[acked - j].offset;
                image[from..].fill(0);
            }
            let survivors = (acked - j) as u64;
            match recover(&image, id, anchor) {
                Ok(r) if r.commits.len() as u64 == survivors => {
                    if j > 0 {
                        stats.silent_losses += 1;
                        if with_anchor && survivors < anchor_seq {
                            return Err(format!(
                                "loss of {j} below anchor {anchor_seq} not detected"
                            ));
                        }
                    }
                }
                Err(RecoverError::LostAckedTail {
                    anchor_seq: a,
                    last_seq,
                }) => {
                    if !(with_anchor && a > last_seq && last_seq == survivors) {
                        return Err(format!("unexpected lost-tail report a={a} last={last_seq}"));
                    }
                    stats.detected_errors += 1;
                }
                other => return Err(format!("drop j={j} acked={acked}: {other:?}")),
            }
            stats.cases += 1;
        }
    }
    if with_anchor && stats.max_silent_window > lag {
        return Err(format!(
            "silent window {} exceeds lag {lag}",
            stats.max_silent_window
        ));
    }
    Ok(stats)
}

/// Record k+1 reaches the device without record k (reordering across a missing barrier).
pub fn reorder_across_records() -> Check {
    let mut stats = Stats {
        suite: "reorder_later_record_survives",
        ..Stats::default()
    };
    let mut w = Writer::new(1);
    let mut rng = Rng(19);
    commit_sizes(&mut w, &mut rng, &SIZES);
    let full = w.wal.durable.clone();
    let id = w.id;
    let all = recover(&full, id, None).map_err(|e| format!("{e:?}"))?;
    for (k, c) in all.commits[..all.commits.len() - 1].iter().enumerate() {
        for torn in [false, true] {
            let mut image = full.clone();
            let (from, to) = (c.offset, c.offset + c.aligned_len());
            let cut = if torn { from + c.content_len / 2 } else { from };
            image[cut..to].fill(0);
            match recover(&image, id, None) {
                Err(RecoverError::Corruption(_)) => stats.detected_errors += 1,
                other => {
                    return Err(format!(
                        "k={k} torn={torn}: expected corruption, got {other:?}"
                    ));
                }
            }
            stats.cases += 1;
        }
    }
    Ok(stats)
}

/// A durable commit whose flush fails must not be acknowledged, and the writer must refuse more.
pub fn fail_flush() -> Check {
    let mut stats = Stats {
        suite: "fail_flush",
        ..Stats::default()
    };
    for fail_at in 1..=12_u64 {
        let mut w = Writer::new(1);
        w.fail_flush_at = Some(fail_at);
        let mut rng = Rng(23 + fail_at);
        let id = w.id;
        let mut failed = false;
        for &size in SIZES.iter().cycle().take(14) {
            let owned = frames_of(&mut rng, size);
            match w.commit(&Frames(&borrow(&owned))) {
                Ok(_) if failed => return Err("acknowledged after a failed flush".into()),
                Ok(_) => {}
                Err(SimError::FlushFailed) => failed = true,
                Err(SimError::Poisoned) => {
                    stats.cases += 1;
                    stats.detected_errors += 1;
                }
            }
        }
        // The failed record may or may not have reached the media, whole or in part.
        let pending = w.wal.pending.len();
        for n in 0..=pending {
            let mut images = vec![w.wal.image_with(n)];
            if n < pending {
                let (at, bytes) = &w.wal.pending[n];
                let mut image = w.wal.image_with(n);
                splice(&mut image, *at, &bytes[..bytes.len() / 2]);
                images.push(image);
            }
            for image in images {
                let got =
                    recover(&image, id, None).map_err(|e| format!("fail_at={fail_at}: {e:?}"))?;
                let acked: Vec<u64> = w.acked.iter().map(|a| a.0).collect();
                let recovered = seqs(&got);
                let missing = acked.iter().any(|s| !recovered.contains(s));
                let extra = recovered.len() > acked.len() + 1;
                if missing || extra {
                    return Err(format!(
                        "fail_at={fail_at}: acked {acked:?} recovered {recovered:?}"
                    ));
                }
                stats.cases += 1;
                stats.accepted_exact += 1;
            }
        }
    }
    Ok(stats)
}

/// Recovery repeated; repair interrupted at every sector boundary and at sampled byte offsets.
pub fn interrupted_repair() -> Check {
    let mut stats = Stats {
        suite: "interrupted_repair_and_repeat",
        ..Stats::default()
    };
    let mut w = Writer::new(1);
    let mut rng = Rng(29);
    commit_sizes(&mut w, &mut rng, &SIZES);
    let full = w.wal.durable.clone();
    let id = w.id;
    let all = recover(&full, id, None).map_err(|e| format!("{e:?}"))?;
    for (k, c) in all.commits.iter().enumerate() {
        for cut in (1..c.content_len).step_by(97) {
            let mut image = full[..c.offset + cut].to_vec();
            image.resize(CAPACITY, 0);
            // Make the torn region noisy, as real torn writes are.
            for (i, b) in image[c.offset + cut..c.offset + cut + 300]
                .iter_mut()
                .enumerate()
            {
                *b = (i as u8).wrapping_mul(7) | 1;
            }
            let r = recover(&image, id, None).map_err(|e| format!("k={k}: {e:?}"))?;
            if r.commits.len() != k || r.tail != Tail::Torn {
                return Err(format!(
                    "k={k} cut={cut}: {} commits, tail {:?}",
                    r.commits.len(),
                    r.tail
                ));
            }
            let extent = image.len() - r.valid_end;
            let mut steps: Vec<usize> = (0..=extent).step_by(SECTOR).collect();
            steps.extend((0..SECTOR).step_by(13));
            for z in steps {
                let mut partial = image.clone();
                partial[r.valid_end..r.valid_end + z].fill(0);
                let again =
                    recover(&partial, id, None).map_err(|e| format!("k={k} z={z}: {e:?}"))?;
                if seqs(&again) != seqs(&r) {
                    return Err(format!("k={k} z={z}: interrupted repair changed commits"));
                }
                let mut finished = partial;
                repair_zero(&mut finished, &again);
                let last = recover(&finished, id, None).map_err(|e| format!("{e:?}"))?;
                if seqs(&last) != seqs(&r) || last.tail != Tail::Clean {
                    return Err(format!("k={k} z={z}: repair did not converge"));
                }
                stats.cases += 1;
            }
            stats.rejected_incomplete += 1;
        }
    }
    Ok(stats)
}

fn single_record(mut other: Writer, skip: usize) -> Vec<u8> {
    let mut rng = Rng(99);
    let mut found = Vec::new();
    for i in 0..=skip {
        let before = other.tail;
        commit_sizes(&mut other, &mut rng, &[500]);
        if i == skip {
            found = other.wal.durable[before..other.tail].to_vec();
        }
    }
    found
}

/// Valid-looking bytes that are not part of this log: other epoch, other database, replayed
/// older sequence (ignored), and a genuine record with a sequence gap (corruption).
pub fn stale_foreign_gap() -> Check {
    let mut stats = Stats {
        suite: "stale_foreign_and_gap_records",
        ..Stats::default()
    };
    let mut w = Writer::new(2);
    commit_sizes(&mut w, &mut Rng(31), &SIZES[..4]);
    let id = w.id;
    let base = w.wal.durable.clone();
    let n = SIZES[..4].len();
    let at = w.tail;
    let mut foreign_epoch = Writer::new(3);
    foreign_epoch.chain.next_seq = n as u64 + 1;
    foreign_epoch.chain.next_lsn = 1;
    let mut other_db = Writer::new(2);
    other_db.id.database_id[0] ^= 0xff;
    other_db.chain.next_seq = n as u64 + 1;
    let candidates = [
        ("foreign_epoch", single_record(foreign_epoch, 0)),
        ("other_database", single_record(other_db, 0)),
        ("replayed_old_seq", single_record(Writer::new(2), 1)),
    ];
    for (name, bytes) in candidates {
        let mut image = base.clone();
        image[at..at + bytes.len()].copy_from_slice(&bytes);
        let got = recover(&image, id, None).map_err(|e| format!("{name}: {e:?}"))?;
        if got.commits.len() != n {
            return Err(format!("{name}: accepted {} want {n}", got.commits.len()));
        }
        stats.cases += 1;
        stats.rejected_incomplete += 1;
    }
    let mut gap = Writer::new(2);
    commit_sizes(&mut gap, &mut Rng(31), &SIZES[..4]);
    gap.chain.next_seq += 1;
    gap.chain.next_lsn += 7;
    commit_sizes(&mut gap, &mut Rng(5), &[300]);
    match recover(&gap.wal.durable, id, None) {
        Err(RecoverError::Corruption(_)) => {
            stats.detected_errors += 1;
            stats.cases += 1;
        }
        other => return Err(format!("gap: {other:?}")),
    }
    Ok(stats)
}

/// A valid checksum does not prove acknowledgment, and a self-consistent older log is valid.
pub fn rollback_and_anchor() -> Check {
    let mut stats = Stats {
        suite: "rollback_and_anchor_integrity",
        ..Stats::default()
    };
    let mut w = Writer::new(1);
    let mut rng = Rng(37);
    let id = w.id;
    let mut snapshots = Vec::new();
    for i in 0..10 {
        commit_sizes(&mut w, &mut rng, &[300 + i * 100]);
        if i % 3 == 2 {
            w.background_anchor().map_err(|e| format!("{e:?}"))?;
        }
        snapshots.push((
            w.wal.durable.clone(),
            w.anchor.durable.clone(),
            w.acked.len(),
        ));
    }
    let (_, new_anchor, _) = snapshots.last().cloned().ok_or("no snapshots")?;
    let anchor_new = read_anchor(&new_anchor, id).ok_or("no anchor")?;
    // 1. An older, self-consistent WAL restored next to the newer anchor.
    for (old_wal, _, n_old) in &snapshots[..snapshots.len() - 1] {
        let silent = recover(old_wal, id, None);
        if !matches!(&silent, Ok(r) if r.commits.len() == *n_old) {
            return Err(
                "older self-consistent log should recover silently without an anchor".into(),
            );
        }
        stats.silent_losses += 1;
        let detect = (*n_old as u64) < anchor_new.seq;
        match (recover(old_wal, id, Some(anchor_new)), detect) {
            (Err(RecoverError::LostAckedTail { .. }), true) => stats.detected_errors += 1,
            (Ok(_), false) => {}
            (other, _) => return Err(format!("rollback n_old={n_old}: {other:?}")),
        }
        stats.cases += 1;
    }
    // 2. The log confirms (in a later record) an anchor the anchor file no longer has.
    commit_sizes(&mut w, &mut rng, &[250]);
    let wal2 = w.wal.durable.clone();
    let stale = Anchor {
        seq: 1,
        body_crc: w.acked[0].1,
        counter: 1,
    };
    match recover(&wal2, id, Some(stale)) {
        Err(RecoverError::Corruption(_)) => stats.detected_errors += 1,
        other => return Err(format!("anchor rollback: {other:?}")),
    }
    stats.cases += 1;
    // 3. A crash mid-write of the newest anchor slot leaves a torn slot that no record has
    //    confirmed yet: the previous slot is used and recovery succeeds.
    let before = read_anchor(&w.anchor.durable, id).ok_or("no anchor")?;
    w.background_anchor().map_err(|e| format!("{e:?}"))?;
    let newest = read_anchor(&w.anchor.durable, id).ok_or("no anchor")?;
    if newest.counter != before.counter + 1 {
        return Err("anchor counter did not advance".into());
    }
    let mut torn = w.anchor.durable.clone();
    let (slot, _) = encode_anchor(id, newest);
    for b in &mut torn[slot + 20..slot + 60] {
        *b ^= 0x55;
    }
    if read_anchor(&torn, id) != Some(before) {
        return Err("torn anchor slot was not ignored".into());
    }
    recover(&w.wal.durable, id, read_anchor(&torn, id))
        .map_err(|e| format!("torn anchor: {e:?}"))?;
    stats.cases += 1;
    Ok(stats)
}

pub fn run_all() -> Result<Vec<Stats>, String> {
    let mut out = vec![
        truncation_sweep(Fill::Zero)?,
        truncation_sweep(Fill::Stale)?,
        truncation_sweep(Fill::Extend)?,
        sector_subsets()?,
        group_truncation()?,
        reorder_across_records()?,
        fail_flush()?,
        interrupted_repair()?,
        stale_foreign_gap()?,
        rollback_and_anchor()?,
        drop_suffix(1, false)?,
    ];
    for (lag, name) in [
        (1, "drop_suffix_anchor_lag_1"),
        (4, "drop_suffix_anchor_lag_4"),
        (16, "drop_suffix_anchor_lag_16"),
    ] {
        let mut s = drop_suffix(lag, true)?;
        s.suite = name;
        out.push(s);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncation_every_byte() {
        for fill in [Fill::Zero, Fill::Stale, Fill::Extend] {
            truncation_sweep(fill).unwrap();
        }
    }

    #[test]
    fn reordered_sectors() {
        sector_subsets().unwrap();
    }

    #[test]
    fn group_commit_prefix() {
        group_truncation().unwrap();
    }

    #[test]
    fn lost_tail_with_and_without_anchor() {
        let none = drop_suffix(1, false).unwrap();
        assert_eq!(none.detected_errors, 0, "no anchor can detect nothing");
        assert!(none.silent_losses > 0);
        for lag in [1, 4, 16] {
            let s = drop_suffix(lag, true).unwrap();
            assert!(s.detected_errors > 0);
            assert!(s.max_silent_window <= lag);
        }
    }

    #[test]
    fn later_record_without_earlier_is_corruption() {
        reorder_across_records().unwrap();
    }

    #[test]
    fn failed_flush_is_never_acknowledged() {
        fail_flush().unwrap();
    }

    #[test]
    fn repair_is_idempotent_and_interruptible() {
        interrupted_repair().unwrap();
    }

    #[test]
    fn stale_foreign_and_gap() {
        stale_foreign_gap().unwrap();
    }

    #[test]
    fn rollback_needs_an_anchor() {
        rollback_and_anchor().unwrap();
    }
}
