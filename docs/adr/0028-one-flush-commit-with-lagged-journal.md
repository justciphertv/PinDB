# ADR 0028. Opt-in one-flush commit: the recovery journal trails the acknowledged commits

**Status: Accepted as an opt-in, experimental durability level. Not the default.** The owner chose to build it
on Dec 26, 2026 ("One flush per commit"), after saying "Not yet" twice. The two-flush commit stays the default
(AGENTS.md). Physical power-loss testing is **not done**, so this level is not qualified on any device.

## Context

A durable commit syncs the WAL, then syncs the recovery journal slot that names the new commit's end
(`RecoveryJournal::advance`). The second flush is what lets recovery notice a device that dropped flushed WAL
bytes of an acknowledged commit, with no window ([ADR 0017](0017-durable-commit-architecture.md)). SQLite's WAL
mode with `synchronous=FULL` syncs once per commit and has no such detection. The Dec 26 release-gate runs
([gate-cloud-b7434a5](../../benchmarks/raw/gate-cloud-b7434a5/README.md)) left inserts at 0.50–0.58x and durable
updates at 0.50–0.66x SQLite, and the second flush is a large share of both.

ADR 0017 proposed a single-flush log with a lagged anchor and a new log format (`PSFW`,
[spec](../research/SINGLE_FLUSH_COMMIT.md)). This ADR gets the same guarantee without a format change.

## Decision

`TransactionConfig::one_flush_commit: Option<AnchorLag>` (default `None`), and `WalTree::set_anchor_lag`
underneath it. With `Some(lag)`:

1. A commit group is acknowledged once its WAL bytes are synced. The journal is not written for it.
2. The journal records the newest acknowledged boundary, with its usual write and sync, when the
   `lag.commits`-th unrecorded group commits (inline, before that group is acknowledged); when the commit
   worker has had no command for `lag.delay` after the first unrecorded group; at every checkpoint and
   rotation; when the lag is changed or turned off; and when the worker stops. `AnchorLag::DEFAULT` is 16
   groups or 5 ms, ADR 0017's proposal.
3. In memory the journal keeps the newest acknowledged boundary, so snapshot revisions and
   `write_transaction_at` conflict checks move with every commit, recorded or not.
4. A failed journal write closes the database as before. The acknowledged commits are already in the
   synced WAL.

**No file changes.** Recovery already scans the whole active WAL, requires the recorded boundary to be in it,
and accepts every complete, chained batch after it (the ambiguous-commit rule), then records the newest one
before replay. A lagged journal is the same situation with more than one group after the boundary, so these
files open the same way in this build with the option off and in every build that reads them today. The
journal still selects generations, and a rotation records the last boundary before activating its successor
(`RecoveryJournal::activate` requires it).

## What is kept and what is weakened

Kept: atomic groups; every acknowledged commit recovered after a process crash, and after power loss on a
device that honors flush (its WAL bytes were synced before the acknowledgment); torn appends cut only after
every complete record and the recorded boundary validate (ADR 0020); a WAL that ends before the recorded
boundary refused; generation selection; failed syncs never acknowledged.

Weakened, only with the option on: if the device drops flushed WAL bytes, the loss of trailing groups after the
recorded boundary (at most `lag.commits` groups, or the groups of the last `lag.delay`) is not detected, and
recovery opens at the newest complete batch. A damaged batch inside that window ends the log there in the same
way: the later acknowledged groups of the window are dropped without an error. Outside the window detection is
unchanged. This is the detection SQLite's WAL mode has, bounded. ADR 0017's spec adds a probe for valid records
after a damaged one, which would turn the second case into an error; it is not built here.

**Correction (Dec 29, 2026, finding 43 of an external review).** "Opens at the newest complete batch" is not
what such a device gets. A group's pages are written to the tree file once its WAL bytes are synced, before the
journal names it, so the tree can already hold pages of the groups the device dropped. Recovery replays the WAL
that is left over those pages, and the database opens, without an error, in a state that never existed, with
the dropped groups partly applied. A device that keeps what it flushed is not affected, and neither is the
default two-flush commit, which names each group in the journal before its pages reach the tree. The fix is to
write a group's pages to the tree only after the journal names it, built on Dec 30 (below). Since ADR 0032 a final
record that fails to decode after the recorded boundary, with nothing after it, is cut as a torn append; on such
a device it can be an acknowledged group, with the same result.

**Pages wait for the journal (Dec 30, 2026, the fix for finding 43).** With the option on, a group whose
boundary the journal does not record yet keeps its page images in memory, in a set the tree file's store and
every snapshot file read first, so reads see the group at once. The images are written to the tree file, in
page order, as soon as the journal records a boundary: the `lag.commits`-th group, the delay, a checkpoint, a
rotation, a lag change or the worker's stop. A group that would bring the set past 1024 pages (8 MiB of
images) records its boundary inline instead, so the set stays bounded. The tree file therefore only ever holds
pages of groups the journal names, and a device that drops flushed WAL bytes after the recorded boundary finds
the tree as that boundary left it: recovery replays what WAL is left and opens at the newest complete batch, a
state that existed. A process stop with pages held loses only memory; their groups are in the synced WAL and
replayed. A tree sync, and any other page write, is refused while pages are held. No file format changes.
The correction above still describes a final record that fails to decode: a dropped acknowledged group after
the boundary is still not detected, which is the window this level gives up.

## Evidence

- Tests (`wal_tree/one_flush.rs`, `database/tests.rs`): the boundary is recorded every `lag` groups and at
  checkpoint and rotation; commits after the recorded boundary survive a stop without checkpoint, opened with
  the option off; a torn append after them is cut (`open`) or refused (`open_strict`); losing WAL bytes inside
  the window opens at the last complete batch, and below the recorded boundary is refused; process stops at
  several hundred offsets of appends in the window recover the acknowledged prefix; revisions move with
  unrecorded commits; a failed journal write requires reopening and loses no acknowledged commit; the worker
  records the boundary after the delay.
- `pinpower kill-cycles --one-flush` (process kills with an off-process acknowledgment ledger) passes.
- Benchmarks: [one-flush-commit](../../benchmarks/raw/one-flush-commit/README.md) (cloud VM, provisional).

- `unrecorded_groups_leave_the_tree_file_untouched` (`wal_tree/one_flush.rs`): 21 unrecorded groups leave the
  tree file byte for byte as the checkpoint left it; with every WAL byte after the checkpoint dropped, the open
  finds exactly the checkpointed rows and the tree verifies. It fails without the fix.

## Not done

Physical
power-loss qualification, the probe for valid records after a damaged one, decoder fuzzing beyond
the existing WAL targets, and real-hardware numbers. Making this the default needs all of them and the owner's
approval.
