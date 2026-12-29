// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Recovery verification after a crash.
//!
//! 1. Storage: `WalTree::open_strict` validates the whole WAL and the recovery journal and
//!    replays the batches after the last checkpoint; `validate` then walks every reachable page
//!    (decoding, key order, separator bounds, uniform depth, no shared pages, sibling chain). A
//!    strict-open failure is reported; verification can then try `WalTree::open`, which only
//!    repairs an incomplete final record that is provably unacknowledged, and reports that too.
//! 2. Relational: the catalog opens, and per writer the `txlog` rows are exactly `1..=L` with the
//!    derived values, `heads` agrees, and `acked <= L <= intended` against the ledger.
//! 3. Repeated recovery: the database is checkpointed, closed and reopened `cycles` times and the
//!    checks repeated, so recovery is shown to be stable, not one-shot.

use std::collections::BTreeMap;
use std::path::Path;

use pincore::wal_file::WalFileError;
use pincore::wal_tree::{WalTree, WalTreeError};

use crate::Fallible;
use crate::ledger::Marks;
use crate::workload::{self, MAX_PAGES};

#[derive(Default)]
pub struct Report {
    pub lines: Vec<String>,
    pub failures: Vec<String>,
}

impl Report {
    fn note(&mut self, line: impl Into<String>) {
        self.lines.push(line.into());
    }

    fn fail(&mut self, line: impl Into<String>) {
        let line = line.into();
        self.lines.push(format!("FAIL {line}"));
        self.failures.push(line);
    }
}

#[derive(Clone, Copy)]
pub enum OpenMode {
    /// After a process kill: only an incomplete final WAL record may be rejected, and it must
    /// then be repaired. A killed `write` can stop part way on Linux, so a group that was never
    /// acknowledged can be left torn. Every other check still applies.
    AfterKill,
    /// Any strict rejection is followed by a repairing open.
    RepairTail,
}

/// Storage-level check. Returns whether the database is usable afterwards.
fn storage(dir: &Path, report: &mut Report, mode: OpenMode) -> bool {
    let (tree, wal) = (workload::tree_path(dir), workload::wal_path(dir));
    match WalTree::open_strict(&tree, &wal, MAX_PAGES, workload::start()) {
        Ok(opened) => {
            report.note("storage.open=strict-ok");
            match opened.validate() {
                Ok(stats) => report.note(format!(
                    "storage.validate=ok height={} leaves={} interior={} entries={}",
                    stats.height, stats.leaf_pages, stats.interior_pages, stats.entries
                )),
                Err(error) => report.fail(format!("storage.validate: {error}")),
            }
            true
        }
        Err(strict)
            if matches!(mode, OpenMode::AfterKill)
                && !matches!(
                    strict,
                    WalTreeError::Wal(WalFileError::IncompleteTail { .. })
                ) =>
        {
            report.fail(format!("storage.open: strict reopen failed ({strict})"));
            false
        }
        Err(strict) => {
            report.note(format!("storage.open=strict-rejected ({strict})"));
            match WalTree::open(&tree, &wal, MAX_PAGES, workload::start()) {
                Ok(opened) => {
                    report.note("storage.open=tail-repaired");
                    if let Err(error) = opened.validate() {
                        report.fail(format!("storage.validate after repair: {error}"));
                    }
                    true
                }
                Err(error) => {
                    report.fail(format!("storage.open: unrecoverable ({error})"));
                    false
                }
            }
        }
    }
}

/// Relational and ledger checks on an open database.
fn relational(
    db: &pincore::relational::RelationalDatabase,
    ledger: &BTreeMap<u32, Marks>,
    report: &mut Report,
    label: &str,
) -> Fallible<()> {
    let mut writers = workload::writers(db)?;
    writers.extend(ledger.keys().copied());
    writers.sort_unstable();
    writers.dedup();
    let (mut rows, mut in_flight) = (0u64, 0u64);
    for writer in writers {
        let (last, total) = workload::head(db, writer)?;
        let mut expected = 1u64;
        let mut sum = 0i64;
        let mut bad = None;
        workload::visit_writer(db, writer, |seq, a, b, payload| {
            if bad.is_none() {
                if seq != expected {
                    bad = Some(format!("gap: expected seq {expected}, found {seq}"));
                } else if a != workload::a_of(writer, seq)
                    || b != workload::b_of(writer, seq)
                    || payload != workload::payload_of(writer, seq).as_slice()
                {
                    bad = Some(format!("row {seq} has wrong values"));
                }
            }
            sum = sum.wrapping_add(a);
            expected = seq + 1;
            Ok(())
        })?;
        let present = expected - 1;
        rows += present;
        if let Some(problem) = bad {
            report.fail(format!("{label} writer {writer}: {problem}"));
        }
        if present != last || sum != total {
            report.fail(format!(
                "{label} writer {writer}: heads ({last}, {total}) disagree with txlog ({present}, {sum}) — torn transaction"
            ));
        }
        let mark = ledger.get(&writer).copied().unwrap_or_default();
        if present < mark.acked {
            report.fail(format!(
                "{label} writer {writer}: LOST ACKNOWLEDGED COMMITS {}..={} (recovered {present})",
                present + 1,
                mark.acked
            ));
        }
        if present > mark.intended {
            report.fail(format!(
                "{label} writer {writer}: {present} commits recovered but only {} were attempted",
                mark.intended
            ));
        }
        in_flight += u64::from(present > mark.acked);
    }
    report.note(format!(
        "{label}.rows={rows} {label}.unacknowledged_but_durable={in_flight}"
    ));
    let read = db.begin_read()?;
    let txlog = read.open_table("public", "txlog")?;
    let check = txlog.verify_indexes()?;
    if check.missing + check.mismatched + check.unexpected != 0 {
        report.fail(format!(
            "{label}: txlog index disagrees with rows (missing {}, mismatched {}, unexpected {})",
            check.missing, check.mismatched, check.unexpected
        ));
    }
    report.note(format!("{label}.index_entries={}", check.entries));
    Ok(())
}

/// Full verification: storage, relational, then `cycles` close/reopen rounds.
pub fn verify(dir: &Path, ledger: &BTreeMap<u32, Marks>, cycles: u32, mode: OpenMode) -> Report {
    let mut report = Report::default();
    let acked: u64 = ledger.values().map(|m| m.acked).sum();
    report.note(format!(
        "ledger.writers={} ledger.acked={acked}",
        ledger.len()
    ));
    if !storage(dir, &mut report, mode) {
        return report;
    }
    for cycle in 0..=cycles {
        let label = if cycle == 0 {
            "recovery".to_owned()
        } else {
            format!("cycle{cycle}")
        };
        let db = match workload::open(dir) {
            Ok(db) => db,
            Err(error) => {
                report.fail(format!("{label}: relational open failed ({error})"));
                return report;
            }
        };
        if let Err(error) = relational(&db, ledger, &mut report, &label) {
            report.fail(format!("{label}: check error ({error})"));
        }
        if let Err(error) = db.checkpoint() {
            report.fail(format!("{label}: checkpoint failed ({error})"));
        }
        if let Err(error) = db.shutdown() {
            report.fail(format!("{label}: shutdown failed ({error})"));
        }
    }
    report
}

#[cfg(test)]
#[test]
fn after_a_kill_only_a_torn_final_record_is_repaired() {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    let dir = std::env::temp_dir().join(format!(
        "pinpower-kill-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&dir).unwrap();
    let tree_path = workload::tree_path(&dir);
    let wal_path = workload::wal_path(&dir);
    let mut tree = WalTree::create(&tree_path, &wal_path, MAX_PAGES, workload::start()).unwrap();
    tree.insert(1, b"key", b"value").unwrap();
    // The log may end before the file does, in zeros written ahead of it (ADR 0032).
    let end = usize::try_from(tree.wal_bytes()).unwrap();
    drop(tree);
    let original = fs::read(&wal_path).unwrap();
    let mut torn = original[..end].to_vec();
    torn.extend_from_slice(b"PNW");
    torn.resize(torn.len().max(original.len()), 0);
    fs::write(&wal_path, &torn).unwrap();

    let mut killed = Report::default();
    let killed_ok = storage(&dir, &mut killed, OpenMode::AfterKill);
    let after_kill = fs::read(&wal_path).unwrap();

    // Damage inside a complete record is not a torn tail and still fails, changing nothing.
    let mut damaged = original.clone();
    let middle = end - 100;
    damaged[middle] ^= 0xff;
    fs::write(&wal_path, &damaged).unwrap();
    let mut corrupt = Report::default();
    let corrupt_ok = storage(&dir, &mut corrupt, OpenMode::AfterKill);
    let after_corrupt = fs::read(&wal_path).unwrap();
    fs::remove_dir_all(&dir).unwrap();

    assert!(killed_ok);
    assert!(killed.failures.is_empty(), "{:?}", killed.failures);
    assert!(
        killed
            .lines
            .iter()
            .any(|line| line == "storage.open=tail-repaired")
    );
    assert_eq!(after_kill, original[..end]);
    assert!(!corrupt_ok);
    assert_eq!(corrupt.failures.len(), 1);
    assert_eq!(after_corrupt, damaged);
}
