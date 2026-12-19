# Write-path profile (revision 93aa3a5)

Measurement and analysis only: no engine behavior, durability or persistent format changed. Instrumentation is
`crates/pincore/src/profile.rs` (compiled out unless `pincore/staging-profile`) plus `pinprofile writepath`.
Raw data and method: [benchmarks/raw/write-path-profile](../benchmarks/raw/write-path-profile/README.md).

**All numbers are provisional**: Windows 11, i9-9900K, Intel NVMe on `C:` (97% full), 100,000 rows, 16 MiB cache,
500-row insert commits, 3 rounds in rotated order, medians. Profiled builds pay about 0.1 µs per phase switch, so
profiled wall time is 2–4 µs/row above the plain build (indexed insert, key format 2, WAL v1: 24.8 profiled vs
20.5 plain). Read the phase columns as proportions and compare absolute wall times only between plain builds.
A first matrix on `D:` (USB HDD, ~45 ms fsync) is kept under `d-drive-usb/` and is not used for sync costs.

## 1. Per-row breakdown (key format 2, WAL v1, profiled build, µs/row and share of profiled wall time)

Phases are exclusive (a thread is in exactly one phase), so rows add up to the wall time; "other" is timer and API glue.

| Phase | (a) native indexed | (b) SQL prepared indexed | (c) SQL unprepared indexed | (d) plain (SQL prepared) | (e) durable indexed update, µs/**op** |
|---|---:|---:|---:|---:|---:|
| SQL parse | – | – | 1.20 (3.7%) | – | – |
| SQL bind/plan | – | – | 2.57 (8.0%) | – | – |
| SQL validate + eval + savepoint | – | 2.35 (8.8%) | 2.26 (7.0%) | 2.14 (18.6%) | 37.7 (2.0%) |
| Constraint evaluation | 0.08 (0.3%) | 0.08 (0.3%) | 0.08 | 0.08 (0.7%) | 0.1 |
| Duplicate / unique probes | 1.10 (4.4%) | 1.14 (4.2%) | 1.25 | 0.59 (5.1%) | 0.7 |
| Row encoding | 0.27 (1.1%) | 0.28 (1.0%) | 0.32 | 0.28 (2.4%) | 0.6 |
| Key + index-entry generation | 0.86 (3.5%) | 0.86 (3.2%) | 0.92 | 0.17 (1.5%) | 2.2 |
| Transaction overlay bookkeeping | 2.11 (8.5%) | 2.43 (9.1%) | 2.45 | 1.15 (10.0%) | 3.0 |
| Commit: select + batch + fork + prepare | 1.43 (5.8%) | 1.60 (6.0%) | 1.53 | 0.41 (3.6%) | 6.4 |
| Staging: tree descent | 1.21 (4.9%) | 1.22 (4.6%) | 1.23 | 0.34 (3.0%) | 4.0 |
| Staging: take node for edit (move/copy) | 0.70 (2.8%) | 0.73 (2.7%) | 0.72 | 0.16 (1.4%) | 3.4 |
| Staging: leaf slot edit + buffering | 3.31 (13.3%) | 3.18 (11.9%) | 3.20 | 0.48 (4.2%) | 3.5 |
| Staging: split / redistribute / other / page reads | 4.75 (19.2%) | 3.75 (14.0%) | 3.46 | 0.70 (6.1%) | 65.7 |
| Encode + CRC of staged images | 0.17 (0.7%) | 0.22 (0.8%) | 0.22 | 0.02 | 7.2 |
| WAL frame build | 0.16 (0.6%) | 0.20 (0.7%) | 0.23 | 0.03 | 6.1 |
| History reserve + capture | 1.98 (8.0%) | 2.20 (8.2%) | 2.30 | 0.22 (1.9%) | 115 (6.2%) |
| WAL append (write) | 0.24 (1.0%) | 0.29 (1.1%) | 0.30 | 0.07 | 24.2 |
| WAL sync | 2.54 (10.2%) | 2.73 (10.2%) | 2.81 | 2.28 (19.8%) | 762 (41.3%) |
| Journal write + sync | 1.50 (6.0%) | 1.38 (5.2%) | 1.53 | 1.44 (12.5%) | 693 (37.6%) |
| Publication: tree-file writes | 0.58 (2.3%) | 0.68 (2.6%) | 0.69 | 0.15 (1.3%) | 27.9 |
| Publication: gate, cache invalidate, admit | 0.04 | 0.05 | 0.05 | 0.01 | 4.2 |
| Publication: history + pins | 0.87 (3.5%) | 0.95 (3.6%) | 1.01 | 0.29 (2.5%) | 7.6 |
| Commit tail | 0.42 (1.7%) | 0.50 (1.9%) | 0.58 | 0.14 | 24.2 |
| Other (timers, glue) | 0.50 | −0.10 | 1.52 | 0.31 | 44 |
| **Profiled wall µs/row** | **24.80** | **26.72** | **32.27** | **11.49** | **1,844** |
| **Plain-build wall µs/row** (idxbench: 21.4 / – / – / 8.5 / 1,680) | **20.5** | **22.0** | **27.2** | **8.8** | **1,919** |
| Allocation calls per row | 33.1 | 42.6 | 65.5 | 17.8 (native plain 10.8) | 137 per op |
| Allocated bytes per row | 8.0 KB | 8.6 KB | 11.0 KB | 2.9 KB | 267 KB per op |
| WAL bytes per 500-row commit | 374 KB | 433 KB | 450 KB | 67 KB | 42 KB per op |

Allocations by phase (per row, (b)): tree edit+descent ≈ 13 (9 edit/buffer, 4 descent), split/other 4.3, history capture 4.3 (decoding
each before-image), overlay 5.7, index entries 6.0, SQL eval 5.0 (SQL adds ~9 allocs/row over native), parse 5 and
bind/plan 18 for unprepared SQL. Native indexed, per row: 33. Plain native: 10.8.

Reading the table:

- **Statement cost versus commit cost.** Indexed insert: statement phase 4.6 µs/row native, 7.4 prepared, 12.0
  unprepared; commit phase about 17–18 µs/row in all three. The SQL front end is therefore at most 3 µs (prepared) or 7 µs
  (unprepared) of the gap; most of the gap is the commit.
- **Staging (tree) is the largest single item**: 10 µs/row of the profiled 24.8 (40%) for four entries (primary key and three
  indexes), i.e. ≈2.5 µs and ≈9 allocations per entry, against 1.6 µs/row for the single plain entry. Encode+CRC and WAL frame
  build are now under 1.5% together: the 13.6B-era encode share has been removed by the earlier staging work.
- **Flushes**: WAL sync + journal sync is 4.0 µs/row indexed (16%) and 3.7 µs/row plain (32%), at 500 rows per commit that is
  ≈1.8 ms per commit, i.e. ≈0.9 ms per flush on this drive. The earlier "WAL append+sync ≈ 48%" profile was a 3.5 MB
  scattered 512-key commit; row-ordered inserts write 0.37 MB and only ≈16% of the commit is I/O.
- **History** (reserve + capture + publish) is 2.8–3.1 µs/row indexed (≈12%), see section 3.
- **Durable indexed update** (1.84 ms profiled, 1.92 ms plain-build here): 79% is the two flushes (762 + 693 µs); everything
  else is ≈0.39 ms, of which history 0.12 ms, staging ≈0.09 ms (5 pages), SQL 0.04 ms.

## 2. Key format 1 vs 2 and WAL v1 vs v2 (plain-build wall µs/row; allocations unchanged by either)

| Workload | KF1 / WAL v1 | KF2 / WAL v1 | KF1 / WAL v2 | KF2 / WAL v2 |
|---|---:|---:|---:|---:|
| native indexed | 22.25 | 20.27→20.51* | 21.70 | 19.66→21.33* |
| SQL prepared indexed | 25.65 | 21.96 | 23.83 | 22.01 |
| SQL unprepared indexed | 31.17 | 27.23 | 29.90 | 25.64 |
| SQL prepared plain | 11.26† | 8.75 | 8.44 | 8.86 |
| native plain | 6.75 | 7.41 | 6.81 | 7.05 |
| durable indexed update, µs/op | 1,837 | 1,919 | 1,755 | 1,813 |

\* first/second matrix on the same code (run-to-run spread ≈ ±5%, as in the 13.6D report); † outlier (profiled 10.9, other
cells 8.4–8.9). Differences among columns are mostly inside the noise. What the formats do change, reliably:

| Per 500-row commit (profiled) | KF1 / v1 | KF2 / v1 | KF1 / v2 | KF2 / v2 |
|---|---:|---:|---:|---:|
| Pages staged (indexed, SQL prepared) | 79.0 | 42.3 | 79.0 | 42.3 |
| Tree images written | 96.6 | 53.2 | 96.6 | 53.2 |
| WAL bytes, indexed | 787 KB | 433 KB | 185 KB | 126 KB |
| WAL sync µs/row | 5.87 / 3.17 (native) | 2.82 / 2.59 | 2.96 / 2.78 | 1.97 / 2.26 |
| Tree + history + publication-write µs/row (native indexed) | 13.0 | 13.4 | 13.1 | 13.4 |

Key format 2 halves pages touched and bytes written; WAL v2 cuts WAL bytes by 40–75% and sync by ≈20–25%; neither moves the
CPU in staging (≈9–10 µs/row), which is dominated by per-entry costs, not per-page costs. That is why 13.6D's byte reductions
barely changed insert times. (The profiled build's native-indexed WAL v2 `wal_frame` column is higher, 0.3–0.75 µs/row, from v2 anchoring.)

## 3. History creation (Stage E question): versions are kept that no snapshot can observe

`pinprofile writepath history`, key format 2, WAL v1, one writer, 0 / 1 / 4 read snapshots held open across commits. A
retained version is counted observable when a snapshot other than the committing writers' own pins a sequence in
`[created, replaced)` (approximate for the first touch of a page; counters in `profile.rs`).

| Scenario (per commit) | Pages staged and copied into history | Observable by another snapshot | Unobservable | History keys retained |
|---|---:|---:|---:|---:|
| 500 indexed inserts, 0 snapshots | 32.8 | 0 | **32.8 (100%)** | 2,000 |
| 500 indexed inserts, 1 snapshot | 38.5 | 33.3 | 5.3 | 2,000 |
| 500 indexed inserts, 4 snapshots | 42.3 | 36.9 | 5.3 | 2,000 |
| 500 random updates, 0 snapshots | 871 | 0 | **871 (100%)** | 1,000 |
| 500 random updates, 1 snapshot | 904 | 357 | 547 (61%) | 1,000 |
| 500 random updates, 4 snapshots | 899 | 355 | 544 (61%) | 1,000 |

Findings:

1. `HistoryReservation::retain` is true whenever the budget allows, independent of pins: **every commit decodes
   (`Node::decode`, ~4 allocations per row) and retains every replaced page and every written key**, even with no reader. With
   0 snapshots 100% of retained versions are unobservable. Cost, indexed insert: capture 1.4–1.6 + reservation 0.5 + publish
   0.8–1.0 ≈ 2.9 µs/row (≈12%); plain insert ≈0.5 µs/row; random updates 8.2 (reserve) + 24.6 (capture) + 1.6 µs/row = 34 µs per
   updated row (≈17 ms per 500-row commit of 871 pages), 115 µs of a 1.84 ms single-row update.
2. **Reclamation cannot keep up, so history sits at the 64 MiB budget.** After 12 insert commits with *no* snapshot, 3,848 pages and
   66.1 MB are still accounted (7,301 pages / 66.2 MB after random updates, and it stays at 64–67 MB after the snapshots
   are released). `GC_BUDGET` reclaims 64 entries per commit while a commit retires ≈2,040 (42 pages + 2,000 keys), so the queue
   fills to the cap; a reservation then loops reclaiming under the gate (random update `hist_reserve` 8 µs/row). With one old
   snapshot a 500-row random-update commit retains ≈7 MB (904 pages), and the 64 MiB budget refuses commits (`HistoryFull`) after
   ≈5 such commits; this is why the history runs use 3 update commits when a snapshot is held.
3. Keys (192 B charge each, 2,000 per indexed commit = 384 KB) cost more budget than the pages (42 × 8.4 KB = 353 KB).
4. A snapshot that is older than everything keeps only the *first* version of each page alive: 61% of retained update versions
   are unobservable even with a snapshot held (a page rewritten twice inside the snapshot's window needs only the older image).

## 4. Ranked bottlenecks and candidate fixes

Shares are of the plain-build indexed insert (≈21 µs/row) and plain insert (≈8 µs/row); savings are µs/row, from the phases
above after discounting profiler overhead by ≈15%. They are estimates, not measurements of a prototype.

| Rank | Bottleneck | Indexed | Plain | Candidate fix and expected saving |
|---:|---|---:|---:|---|
| 1 | Per-entry B+ tree staging: descent (1.2), node take (0.7), slot edit/buffer (3.3), split/other (4.7); ≈18 allocs/row | 10 | 1.6 | **Batched index maintenance + reusable scratch** (reuse the descent path and leaf for sorted neighbours, scratch `path`/`record` buffers, avoid `Arc::new(Node)` per put): −3 to −4.5 µs and ≈−12 allocs/row. **Mutable in-place page buffers**: encode+CRC is only 0.2 µs/row, so the win is the 8 KiB node copy/`put` (≈1–2 µs), not encoding |
| 2 | Two durable flushes: sync 2.5 + journal 1.5 µs/row (indexed), 3.7 plain (≈0.9 ms each) | 4.0 | 3.7 | No CPU fix. WAL v2/key format 2 shrink sync by ≈1 µs/row (indexed). Removing a flush is excluded by AGENTS.md until a replacement guarantee is qualified |
| 3 | History for versions nobody can observe (reserve + capture + publish, GC at budget) | 2.8–3.1 | 0.5 | **Skip unobservable history** (decide under the publication gate that no other pin is older than the commit; keep the existing `Arc<Node>` from the staging cache instead of decoding): −2.5 µs indexed, −0.4 plain; random updates −0.1 ms/op (−6%) and removes the 64 MiB budget stall. Needs care: a snapshot may begin between capture and publish, so retention must be decided at publish |
| 4 | Transaction overlay, duplicate probes, entry generation, row/key encode, constraints | 4.4 | 2.1 | **Schema-specialized insert execution** (precomputed column plan, one reusable key/value buffer, probe the unique index once, overlay as sorted `Vec` instead of `BTreeMap` + undo log): −2 to −3 µs indexed, −1 µs plain |
| 5 | SQL execution: validate + evaluate + savepoint (prepared) | 2.3 | 2.1 | Same specialized path (skip per-row `Vec<Value>` build, savepoint and revalidation for single-row inserts): −1.5 to −2 µs; unprepared adds parse 1.2 + bind/plan 2.6 (23 allocs) = 3.8 µs: **statement cache**, −3.5 µs |
| 6 | Commit select/batch/fork/prepare/tail | 1.8 | 0.5 | Reuse allocations, avoid rebuilding the mutation list: −0.8 |
| 7 | Publication tree-file writes (46 images/commit, 0.6) | 0.6 | 0.13 | **Write coalescing** (contiguous page runs, vectored writes): ≤ −0.3; pool/cache/gate costs are < 0.1 |

The cost of one durable single-row update is 79% flushes: 0.76 ms WAL sync + 0.69 ms journal, 1.45 ms of 1.84; PinDB's
whole non-flush work is 0.39 ms. SQLite's complete update is 0.83 ms, so ≤0.70 ms is **not reachable with two flushes** at this
device latency whatever the CPU does.

### Which targets are reachable

- **Indexed insert ≤ 6 µs/row (3.0 ms per 500-row commit).** Flushes alone are 4.0 µs/row here (3.1 with WAL v2 + key format 2).
  Combining every CPU fix above (≈ −11 µs of the ≈21) gives ≈10 µs/row. Not reachable with the current commit protocol and
  formats. It needs *both* a compact row/index-entry format (fewer entries/pages: KF2 already halves pages and WAL v2 cuts
  WAL bytes 40–75%, but the per-entry CPU does not shrink with it) *and* a flush-count or flush-latency change, or a
  much larger commit amortization. Compact formats help the byte-proportional items (sync, tree writes, history), roughly
  2 µs/row, but not the per-entry CPU.
- **Plain insert ≤ 2.4 µs/row (1.2 ms per commit).** Non-flush work could fall from ≈4.4 µs (profiled, ≈3.5 plain build) to
  ≈2 µs with fixes 1, 3, 4 and 5, but two flushes cost 3.4–3.7 µs/row at 500 rows on this drive. Not reachable without a
  single-flush commit (excluded until qualified), a faster journal flush (the opt-in direct journal needs physical power-loss
  qualification) or bigger commits. It does not need compact formats.
- **CPU fixes that do not need compact formats**: 1, 3, 4, 5, 6, 7 (≈ −10 to −11 µs indexed, −2.5 µs plain). Compact formats
  (separately researched) cover the bytes: sync, tree writes, history, WAL volume.

## 5. Caveats

- Provisional: drive ~97% full; one box; 12 measured commits per cell × 3 rounds; ±5% noise between PinDB builds.
- Instrumentation overhead inflates per-row phases ≈15–20% on indexed inserts; the unattributed residual is within ±0.5 µs
  except unprepared SQL (1.5).
- Statement-phase timing of the SQL paths includes `BEGIN`; the native path includes `begin_write`.
- The history observability test is approximate for the first version of a page and counts only snapshots pinned at commit time.
- The SQLite figures quoted are from the 13.6D comparison, not remeasured here.
- Fix savings are estimates from phase shares; none was prototyped.
