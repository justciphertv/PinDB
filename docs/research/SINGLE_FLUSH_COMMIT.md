# Single-flush commit: self-contained WAL transaction (experimental spec)

**Status: experimental research specification. Not implemented in the engine, not enabled by
default, not an approved format.** The engine's opt-in one-flush commit
([ADR 0028](../adr/0028-one-flush-commit-with-lagged-journal.md)) gives this level's guarantee with the
existing WAL and recovery journal instead of this format; the probe of §4 is not part of it. The only code is the isolated prototype
`crates/pinprofile/src/commitproto/` (`format.rs` codec and recovery, `sim.rs` fault simulator,
`bench.rs`), which the engine never calls. Per [AGENTS.md](../../AGENTS.md) a persistent format needs
this specification, version identification, compatibility and migration rules, recovery and corruption
validation and the owner's approval before it can become a default. Context and the comparison with the
other candidates: [DURABLE_COMMIT_ARCHITECTURE.md](DURABLE_COMMIT_ARCHITECTURE.md); decision record
[ADR 0017](../adr/0017-durable-commit-architecture.md).

## 1. Goal and non-goals

One persistence barrier (a flush of the WAL file) on the acknowledgment path, keeping every current
invariant except *zero-window detection of a lost acknowledged tail*, whose replacement is a bounded,
measured window (§6). Non-goals: changing tree pages, the page format, MVCC, or the default two-flush path.

## 2. File layout ("PSFW", revision 1, prototype)

```
 offset 0       512                 …                         tail
 ┌──────────────┬──────────┬──────────┬──────────┬───────────────────┐
 │ file header  │ record 1 │ record 2 │ record 3 │ zeros (preallocated)│
 └──────────────┴──────────┴──────────┴──────────┴───────────────────┘
```

*File header* (one 512-byte sector): magic `PSFW`, revision u16, database id (16 bytes), epoch u64
(generation), base commit sequence, base LSN, CRC32C. Preallocated and zero-filled to a fixed capacity
before first use so a commit never extends the file (no size/metadata update on the ack path).

*Commit record* (sector aligned; `align = 512` in the prototype, a header field in a real format so 4Kn
devices use 4096):

| Part | Bytes | Content |
|---|---:|---|
| Header | 64 | magic `PSFR`, revision, commit sequence u64, first LSN u64, frame count u32, payload length u32, **previous record's body CRC** u32, identity tag u64 (CRC-derived from database id and epoch), **anchor sequence known durable at write time** u64, header CRC32C |
| Payload | n | frames: page id u64, length u32, image bytes (full or compact/delta frames as in WAL v2) |
| Trailer | 16 | magic `PSFC`, content length u32, **CRC32C over header + payload** u32, sequence low 32 bits |
| Padding | to align | zeros, not covered |

A record is *complete* iff header CRC, identity tag, payload bound, trailer magic, length echo, body CRC,
sequence echo and frame tiling all verify, **and** it continues the chain: sequence = previous + 1, first
LSN = previous first LSN + previous frame count, previous-CRC field = previous body CRC. Reasons for each
field: the identity tag rejects bytes left by another database or an earlier generation in a recycled or
preallocated file; the previous-CRC chain and sequence/LSN continuity reject spliced or reordered records;
the trailer's CRC covers the header so a record whose first and last sectors come from different writes does
not validate; the length echo bounds the scan.

*Anchor file* (optional, independent of the log; two alternating 512-byte slots, like the recovery journal
but written lazily): magic `PSFA`, identity tag, anchor sequence, **CRC of that commit's record**, counter,
CRC32C. The newest valid slot (by counter) wins; a torn slot is ignored.

## 3. Writer protocol

```
 commit(txn):
   rec = encode(chain, frames)          # CPU: CRC of the whole record
   pwrite(log, tail, rec)               # one aligned positional write, no file growth
   flush(log)         ═══ the only barrier on the ack path ═══
   chain = advance; tail += len(rec)
   acknowledge
 background (never on the ack path):
   every K acknowledged commits, or T ms after an unanchored ack, or at checkpoint / rotation / close:
     pwrite(anchor, slot[counter%2], {seq = newest acked, crc = its body CRC, counter+1})
     flush(anchor)
     chain.anchor_seq = seq        # the next record carries it
 failure: any write or flush error ⇒ writer poisoned (no further commit, reopen required),
          the transaction is not acknowledged (its record may or may not be on disk)
 group commit: records of one group are concatenated, one write, one flush, acknowledged together
```

A flush that **returns** is the only event that permits an acknowledgment. The anchor only ever names
commits whose own flush has already returned, so the anchor is never ahead of durable data on an honest
device.

## 4. Recovery

```
 recover(image, identity, anchor?):
   header invalid or identity ≠ expected          → error (NoHeader / WrongIdentity)
   walk sector-aligned records from the first:
        complete and continues the chain          → accept, advance chain
        valid record, older sequence (stale)      → stop, tail = torn
        valid record, same/greater seq, broken chain → CORRUPTION
        blank (all-zero header)                   → stop
        incomplete / bad CRC / foreign bytes      → stop, tail = torn
   probe every later sector-aligned offset: a complete record of this generation with
        sequence > last accepted                  → CORRUPTION  (a middle record is bad)
   tail is Clean iff every byte after the last record is zero, else Torn
   anchor present:
        anchor.seq > last accepted                → LOST_ACKED_TAIL (detected)
        anchor.crc ≠ record[anchor.seq].crc       → CORRUPTION (anchor names another history)
        log confirms a newer anchor than the file → CORRUPTION (anchor rolled back)
   result = accepted records, valid_end, tail state, resumed chain
```

*Repair* (for a preallocated file) zeroes everything after `valid_end`; it is idempotent and every
prefix of it recovers to the same accepted set. A strict open rejects a torn tail (as `WalTree::open` did
then, and `WalTree::open_strict` does now); a repairing open trims it.

### State transitions

```
        ┌─────────────┐  complete record, chain OK   ┌────────────┐
        │  scan(next) │ ─────────────────────────────▶│ accepted n │──┐
        └──────┬──────┘                               └────────────┘  │ next sector
               │ blank / invalid / stale                              ◀┘
               ▼
        ┌─────────────┐  complete record of this gen  ┌────────────┐
        │  probe tail │ ─────────────────────────────▶│ CORRUPTION │
        └──────┬──────┘  with seq > last              └────────────┘
               │ none
               ▼
        ┌─────────────┐   anchor.seq > last           ┌──────────────────┐
        │ anchor check│ ─────────────────────────────▶│ LOST_ACKED_TAIL  │
        └──────┬──────┘                               └──────────────────┘
               ▼
        open at last accepted commit (tail Clean or Torn→repair)
```

## 5. What the simulator verifies (`pinprofile commitproto sim`, also `cargo test -p pinprofile`)

Results in [`sim-results.csv`](../../benchmarks/raw/durable-commit/sim-results.csv). Seven records of
20–2,600 payload bytes, sized so content lengths fall below, on and above sector boundaries.

| Suite | Cases | Verified |
|---|---:|---|
| `truncate_every_byte_{zero_fill,stale_fill,file_extended}` | 3 × 8,711 | cut the newest record at **every byte boundary**, with zero fill, stale valid-looking bytes of an earlier generation, or a shortened file: recovery accepts exactly the commits whose bytes are all present (oracle: byte equality), tail state correct, recovery deterministic, repair converges |
| `sector_subsets_reordered_tear` | 192 | every subset of the record's sectors persisted (all 2ⁿ for n ≤ 10, plus single-missing and 2,000 random subsets for larger records), missing sectors zero or stale: accepted iff every sector present |
| `group_commit_truncate_every_byte` | 2,561 | three records, one write: accepted records form a prefix, never part of a record |
| `reorder_later_record_survives` | 12 | record k+1 present and record k missing or torn: **corruption**, not a silent shorter log |
| `fail_flush` | 126 | failed flush at each of the first 12 flushes: never acknowledged, writer poisoned, recovered set ⊇ acknowledged and ⊆ acknowledged ∪ {failed}, for whole, none and half-written records |
| `interrupted_repair_and_repeat` | 16,181 | torn tails with noisy bytes; repair interrupted at every sector boundary and every 13th byte of the first sector; recovery after each interruption and after completion is identical |
| `stale_foreign_and_gap_records` | 4 | valid-CRC records of another epoch, another database, a replayed old sequence are ignored; a genuine record with a sequence gap is corruption |
| `rollback_and_anchor_integrity` | 11 | nine older self-consistent logs recover silently without an anchor; with the newest anchor, those older than it are `LOST_ACKED_TAIL`; an older anchor file is detected by the log's confirmation; a torn newest anchor slot falls back to the previous one |
| `drop_suffix_no_anchor` | 860 | device drops the last j flushed records: 820 of 860 loss cases silent (the 40 are j = 0) |
| `drop_suffix_anchor_lag_{1,4,16}` | 1,720 / 1,090 / 910 | with a lagged anchor: loss below the anchor always detected, loss inside the window silent, and the maximum silent window equals the anchor lag (1, 4, 16) |

These are modeled device behaviors (honest flush plus torn and reordered writes, and explicit suffix loss).
They do not model a device that reorders across a completed flush or ignores flushes selectively except by
the `drop_suffix` suite, and they say nothing about physical power loss.

## 6. Guarantee comparison

| Property | Two-flush (default) | Single-flush, no anchor | Single-flush + lagged anchor |
|---|---|---|---|
| Acknowledged commit survives crash, honest device | yes | yes | yes |
| Torn / incomplete transaction never applied | yes | yes (record CRC, tail rule) | yes |
| Corruption before the tail detected | yes | yes (valid record after an invalid one ⇒ corruption) | yes |
| Lost acknowledged tail, device drops flushed bytes | detected, window 0 | silent, unbounded | detected beyond the window; silent within ≤ K commits / T ms |
| Older WAL restored | detected | silent | detected beyond the window |
| Flushes on ack path | 2 | 1 | 1 (+1/K off path) |

The window is a policy: the anchor flush can be forced (a commit option or a fsync-class API) and is always
forced at checkpoint, rotation and clean shutdown. A user who needs window 0 selects two-flush.

## 7. Compatibility and migration (proposal, not implemented)

- The new log has its own magic and revision (`PSFW`); an older reader rejects it as unsupported rather
  than misreading it, and a new reader keeps reading old WAL generations and the recovery journal
  unchanged (rule from [WAL_FORMAT_V2.md](WAL_FORMAT_V2.md)). Tree pages are untouched.
- Enabling happens only at a rotation, per database, by the owner's explicit setting; a generation is
  all-old or all-new. The recovery journal keeps its role for generation selection (a generation record is
  written only at rotation), so the journal format need not change.
- Downgrade: checkpoint and rotate to an old-format empty generation, then open with the old build.
- Interrupted switch: either the old generation is still active or the new one is active and empty.
- Required before any adoption: historical fixtures, crash-matrix extension (lost tail of 1 and k commits,
  torn anchor, crash between anchor and rotation), decoder fuzzing (`pinfuzz`), differential replay against
  the current format, physical power-loss qualification
  ([plan](DURABLE_COMMIT_ARCHITECTURE.md#8-physical-power-loss-qualification-plan-outstanding)) and the owner's approval.

## 8. Known weaknesses of this specification

1. A user value embedded in a payload that happens to be a perfectly valid record of this database could, in a
   torn-tail position, be mistaken for a later valid record and turn a recoverable torn tail into a
   corruption error (an availability issue, not a safety one). It requires knowing the 64-bit identity tag,
   which is derived from the random database id and not exposed through SQL; the identity-tag width
   and a keyed checksum should be reviewed.
2. The probe scan reads the whole tail region (bounded by the preallocated capacity) on every open that
   finds a torn tail; cost not measured.
3. Alignment padding costs space: 16 KiB payload became 20,480 bytes in the benchmark (4 KiB alignment),
   against 25,088 for the current two-write sequence.
4. The anchor timer needs a thread or piggyback; idle databases still have a window of up to T.
5. Nothing here tests concurrent readers or the engine's publication gate; the prototype is a log.
