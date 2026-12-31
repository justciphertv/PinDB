// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! An independent, two-slot journal for the active WAL and its recovery boundary.
//!
//! The caller syncs the WAL before advancing this journal. On recovery it
//! must verify the stored offset and position against the same complete batch.

use std::{
    path::Path,
    time::{Duration, Instant},
};

use pindb_types::{Error, PageGeneration, PageId};

use crate::{
    file_pages::{FilePageError, FilePageStore, MAX_FILE_PAGES},
    format::{PAGE_SIZE, PageImage, decode_slot, encode_page},
    wal::WalIdentity,
    wal_file::{
        FILE_HEADER_SIZE, WalPosition, WalStart, encode_generation_header, log_header_size,
    },
    wal_salt::{SALT_SIZE, Salt},
};

const JOURNAL_MAGIC: &[u8; 4] = b"PNWR";
const SLOT_COUNT: u64 = 3;
const POSITION_SIZE: usize = 24;
const GENERATION_SIZE: usize = 32;

/// Identifies the end of a complete commit batch in the bound WAL generation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RecoveryBoundary {
    pub wal_end: u64,
    pub commit_lsn: u64,
    pub commit_sequence: u64,
}

/// Holds the exclusive journal lock. One write changes only the inactive slot.
pub struct RecoveryJournal {
    store: FilePageStore,
    start: WalStart,
    active: Record,
    /// `Some` for the opt-in one-flush commit: boundaries are recorded durably only every so
    /// many commit groups or after a delay (ADR 0028).
    lag: Option<AnchorLag>,
    /// The newest boundary whose WAL bytes are synced but which no slot records yet.
    pending: Option<RecoveryBoundary>,
    /// Boundaries accepted since the last durable record, and when the first of them was.
    unanchored: u32,
    unanchored_since: Option<Instant>,
    /// CRC32C of the selected slot's image as [`Self::open`] read it, until a record is
    /// written. The file stays locked, so only this handle can change it.
    opened_fingerprint: Option<u32>,
}

/// How far the durable recovery boundary may trail the acknowledged commits in the opt-in
/// one-flush commit. Each commit group's WAL bytes are synced before it is acknowledged; only
/// the journal record naming the newest group is deferred. A device that drops flushed WAL
/// bytes can lose up to this many trailing acknowledged groups without recovery noticing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AnchorLag {
    /// Commit groups after which the boundary is recorded with the group that reaches it.
    pub commits: u32,
    /// How long the commit worker lets an unrecorded boundary wait before recording it.
    pub delay: Duration,
}

impl AnchorLag {
    /// 16 commit groups or 5 ms, the values ADR 0017 proposed.
    pub const DEFAULT: Self = Self {
        commits: 16,
        delay: Duration::from_millis(5),
    };
}

/// The selected generation starts from the tree extent synced at rotation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ActiveGeneration {
    pub(crate) start: WalStart,
    pub(crate) base_slots: u64,
    /// Names the exact header of a generation that may overwrite an older log.
    pub(crate) salt: Option<Salt>,
}

impl ActiveGeneration {
    fn original(start: WalStart) -> Self {
        Self {
            start,
            base_slots: 0,
            salt: None,
        }
    }
}

#[derive(Clone, Copy)]
struct Record {
    generation: PageGeneration,
    active: ActiveGeneration,
    boundary: Option<RecoveryBoundary>,
}

impl RecoveryJournal {
    /// Creates and syncs a journal with an empty boundary.
    pub fn create(path: impl AsRef<Path>, start: WalStart) -> Result<Self, FilePageError> {
        let binding = encode_generation_header(start, JOURNAL_MAGIC)?;
        let mut store = FilePageStore::open_journal(path.as_ref(), true)?;
        let generation = PageGeneration::INITIAL;
        store.write(PageId::new(1).unwrap(), generation, &binding)?;
        store.write_image(
            slot_for(generation),
            &encode_record(start, generation, None)?,
        )?;
        // Reserve both fixed slots on disk before acknowledging initialization.
        store.write_image(PageId::new(3).unwrap(), &[0; PAGE_SIZE])?;
        store.sync()?;
        Ok(Self::with_record(
            store,
            start,
            Record {
                generation,
                active: ActiveGeneration::original(start),
                boundary: None,
            },
        ))
    }

    pub fn open(path: impl AsRef<Path>, start: WalStart) -> Result<Self, FilePageError> {
        let binding = encode_generation_header(start, JOURNAL_MAGIC)?;
        let mut store = FilePageStore::open_journal(path.as_ref(), false)?;
        if store.page_count() != SLOT_COUNT {
            return Err(Error::Corruption("wrong recovery journal size").into());
        }
        if store.read(PageId::new(1).unwrap(), PageGeneration::INITIAL)? != binding {
            return Err(Error::Corruption("recovery journal binding mismatch").into());
        }
        let slots = [PageId::new(2).unwrap(), PageId::new(3).unwrap()];
        let images = [store.read_image(slots[0])?, store.read_image(slots[1])?];
        let left = decode_record(&images[0], start, slots[0], &binding)?;
        let right = decode_record(&images[1], start, slots[1], &binding)?;
        let active = choose_record(left, right)?;
        let selected = usize::from(slot_for(active.generation) == slots[1]);
        let fingerprint = crate::format::crc32c(&images[selected]);
        let mut journal = Self::with_record(store, start, active);
        journal.opened_fingerprint = Some(fingerprint);
        Ok(journal)
    }

    fn with_record(store: FilePageStore, start: WalStart, active: Record) -> Self {
        Self {
            store,
            start,
            active,
            lag: None,
            pending: None,
            unanchored: 0,
            unanchored_since: None,
            opened_fingerprint: None,
        }
    }

    /// Returns the newest valid boundary found or recorded by this handle, including one
    /// accepted under [`AnchorLag`] that no slot records yet.
    pub fn current(&self) -> Result<Option<RecoveryBoundary>, FilePageError> {
        self.store.ensure_open()?;
        Ok(self.pending.or(self.active.boundary))
    }

    /// The newest boundary a journal slot records durably.
    pub fn recorded(&self) -> Result<Option<RecoveryBoundary>, FilePageError> {
        self.store.ensure_open()?;
        Ok(self.active.boundary)
    }

    /// Selects how far later boundaries may trail their commits. `None`, the default,
    /// records every boundary before its commit is acknowledged. Turning the lag off, or
    /// changing it, first records any boundary still waiting.
    pub(crate) fn set_lag(&mut self, lag: Option<AnchorLag>) -> Result<(), FilePageError> {
        if lag.is_some_and(|lag| lag.commits == 0) {
            return Err(Error::LimitExceeded.into());
        }
        if lag != self.lag {
            self.anchor()?;
            self.lag = lag;
        }
        Ok(())
    }

    pub(crate) fn lag(&self) -> Option<AnchorLag> {
        self.lag
    }

    /// When the waiting boundary should be recorded, if one is waiting. A delay too long to add
    /// to the clock never comes due: the boundary waits for its commit count, a checkpoint or
    /// the shutdown.
    pub(crate) fn anchor_due(&self) -> Option<Instant> {
        let lag = self.lag?;
        self.pending?;
        self.unanchored_since
            .and_then(|since| since.checked_add(lag.delay))
    }

    /// Accepted boundaries that no slot records yet.
    pub(crate) fn unanchored(&self) -> u32 {
        self.unanchored
    }

    /// Records the waiting boundary, if any, and syncs it. A failure requires reopening.
    pub(crate) fn anchor(&mut self) -> Result<(), FilePageError> {
        self.anchor_inner(None)
    }

    fn anchor_inner(&mut self, timing: Option<&mut Option<Duration>>) -> Result<(), FilePageError> {
        let Some(boundary) = self.pending else {
            return Ok(());
        };
        self.publish(self.active.active, Some(boundary), timing)
    }

    pub(crate) fn committed_revision(&self) -> Result<(WalStart, u64), FilePageError> {
        let sequence = self.current()?.map_or_else(
            // An empty generation's first commit will be the next sequence.
            // Zero represents the empty original tree when counting from one.
            || self.active.active.start.position.commit_sequence - 1,
            |boundary| boundary.commit_sequence,
        );
        Ok((self.start, sequence))
    }

    /// Syncs a newer boundary. The caller has already synced the matching WAL
    /// batch. If the journal write or sync fails, reopen to determine its state.
    pub fn advance(&mut self, boundary: RecoveryBoundary) -> Result<(), FilePageError> {
        self.advance_inner(boundary, None)
    }

    pub(crate) fn advance_profiled(
        &mut self,
        boundary: RecoveryBoundary,
        timing: &mut Option<Duration>,
    ) -> Result<(), FilePageError> {
        self.advance_inner(boundary, Some(timing))
    }

    fn advance_inner(
        &mut self,
        boundary: RecoveryBoundary,
        timing: Option<&mut Option<Duration>>,
    ) -> Result<(), FilePageError> {
        let previous = self.current()?;
        validate_boundary(self.active.active, boundary)?;
        if previous == Some(boundary) {
            // A previous opener may have observed a complete update after an
            // ambiguous sync. Sync it before acknowledging the same boundary.
            return record_time(timing, || self.store.sync());
        }
        if previous.is_some_and(|previous| !follows(boundary, previous)) {
            return Err(Error::Corruption("recovery boundary regressed").into());
        }
        if let Some(lag) = self.lag {
            // The WAL bytes up to this boundary are synced, so a recovery finds the group
            // after the recorded boundary and accepts it (the ambiguous-commit rule).
            self.pending = Some(boundary);
            self.unanchored += 1;
            self.unanchored_since.get_or_insert_with(Instant::now);
            if self.unanchored < lag.commits {
                return Ok(());
            }
            return self.anchor_inner(timing);
        }
        self.publish(self.active.active, Some(boundary), timing)
    }

    pub(crate) fn active_generation(&self) -> Result<ActiveGeneration, FilePageError> {
        self.store.ensure_open()?;
        Ok(self.active.active)
    }

    pub(crate) fn sync_selected(&mut self) -> Result<(), FilePageError> {
        self.store.sync()
    }

    /// Test-only: makes every later journal operation fail as after a failed sync.
    #[cfg(test)]
    pub(crate) fn poison(&mut self) {
        self.store.require_reopen();
    }

    /// Whether a boundary is waiting to be recorded.
    pub(crate) fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// The selected record's generation and the CRC32C of its whole slot image, which a
    /// clean-close record is bound to.
    pub(crate) fn selected_fingerprint(&self) -> Result<(u64, u32), FilePageError> {
        self.store.ensure_open()?;
        let crc = match self.opened_fingerprint {
            Some(crc) => crc,
            None => {
                crate::format::crc32c(&self.store.read_image(slot_for(self.active.generation))?)
            }
        };
        Ok((self.active.generation.get(), crc))
    }

    /// The caller has synced the checkpointed tree and the successor header.
    pub(crate) fn activate(&mut self, active: ActiveGeneration) -> Result<(), FilePageError> {
        self.store.ensure_open()?;
        validate_generation(self.start, active)?;
        // A successor follows the recorded last commit, so record it first.
        self.anchor()?;
        if !is_successor(self.active, active) {
            return Err(Error::Corruption("invalid recovery journal generation switch").into());
        }
        self.publish(active, None, None)
    }

    fn publish(
        &mut self,
        active: ActiveGeneration,
        boundary: Option<RecoveryBoundary>,
        timing: Option<&mut Option<Duration>>,
    ) -> Result<(), FilePageError> {
        let generation = self
            .active
            .generation
            .checked_next()
            .ok_or(Error::LimitExceeded)?;
        let record = Record {
            generation,
            active,
            boundary,
        };
        let image = encode_generation_record(self.start, record)?;
        let id = slot_for(generation);
        self.opened_fingerprint = None;
        let result = if self.store.uses_direct_writes() {
            // This fixed slot already exists. Direct write-through requests
            // persistence at completion, without a second file flush.
            record_time(timing, || self.store.write_image(id, &image))
        } else {
            self.store
                .write_image(id, &image)
                .and_then(|()| record_time(timing, || self.store.sync()))
        };
        if let Err(error) = result {
            self.store.require_reopen();
            return Err(error);
        }
        self.active = record;
        self.pending = None;
        self.unanchored = 0;
        self.unanchored_since = None;
        Ok(())
    }
}

fn record_time<T>(timing: Option<&mut Option<Duration>>, io: impl FnOnce() -> T) -> T {
    if let Some(timing) = timing {
        let start = Instant::now();
        let result = io();
        *timing = Some(start.elapsed());
        result
    } else {
        io()
    }
}

fn slot_for(generation: PageGeneration) -> PageId {
    PageId::new(3 - generation.get() % 2).unwrap()
}

fn encode_record(
    start: WalStart,
    generation: PageGeneration,
    boundary: Option<RecoveryBoundary>,
) -> Result<PageImage, Error> {
    encode_generation_record(
        start,
        Record {
            generation,
            active: ActiveGeneration::original(start),
            boundary,
        },
    )
}

fn encode_generation_record(start: WalStart, record: Record) -> Result<PageImage, Error> {
    let mut payload = [0; FILE_HEADER_SIZE + POSITION_SIZE + GENERATION_SIZE + SALT_SIZE];
    payload[..FILE_HEADER_SIZE].copy_from_slice(&encode_generation_header(start, JOURNAL_MAGIC)?);
    let position_end = FILE_HEADER_SIZE + POSITION_SIZE;
    let position = &mut payload[FILE_HEADER_SIZE..position_end];
    if let Some(boundary) = record.boundary {
        validate_boundary(record.active, boundary)?;
        position[..8].copy_from_slice(&boundary.wal_end.to_le_bytes());
        position[8..16].copy_from_slice(&boundary.commit_lsn.to_le_bytes());
        position[16..].copy_from_slice(&boundary.commit_sequence.to_le_bytes());
    }
    // The original generation keeps the old journal representation. The
    // extension is present only after the first durable generation switch.
    let len = if record.active == ActiveGeneration::original(start) {
        position_end
    } else {
        let active = record.active;
        let fields = [
            active.start.identity.epoch,
            active.start.position.first_lsn,
            active.start.position.commit_sequence,
            active.base_slots,
        ];
        let generation_end = position_end + GENERATION_SIZE;
        for (output, value) in payload[position_end..generation_end]
            .as_chunks_mut::<8>()
            .0
            .iter_mut()
            .zip(fields)
        {
            *output = value.to_le_bytes();
        }
        if let Some(salt) = active.salt {
            payload[generation_end..].copy_from_slice(salt.bytes());
            payload.len()
        } else {
            generation_end
        }
    };
    encode_page(
        slot_for(record.generation),
        record.generation,
        &payload[..len],
    )
}

fn decode_record(
    image: &PageImage,
    start: WalStart,
    id: PageId,
    expected: &[u8; FILE_HEADER_SIZE],
) -> Result<Option<Record>, FilePageError> {
    let Ok(slot) = decode_slot(image, id) else {
        // A blank slot or a torn write leaves no candidate at this location.
        return Ok(None);
    };
    let payload = slot
        .payload
        .ok_or(Error::Corruption("free recovery journal slot"))?;
    let position_end = FILE_HEADER_SIZE + POSITION_SIZE;
    if slot_for(slot.generation) != id
        || ![0, GENERATION_SIZE, GENERATION_SIZE + SALT_SIZE]
            .iter()
            .any(|extension| payload.len() == position_end + extension)
    {
        return Err(Error::Corruption("invalid recovery journal record layout").into());
    }
    let (binding, rest) = payload.split_at(FILE_HEADER_SIZE);
    if binding != expected {
        return Err(Error::Corruption("recovery journal slot binding mismatch").into());
    }
    let (position, generation) = rest.split_at(POSITION_SIZE);
    let active = if generation.is_empty() {
        ActiveGeneration::original(start)
    } else {
        let (generation, salt) = generation.split_at(GENERATION_SIZE);
        let [epoch, lsn, sequence, base] = read_fields::<4>(generation);
        let salt = match salt.first_chunk() {
            Some(&bytes) => {
                Some(Salt::from_bytes(bytes).ok_or(Error::Corruption("zero WAL salt"))?)
            }
            None => None,
        };
        ActiveGeneration {
            start: WalStart {
                identity: WalIdentity {
                    epoch,
                    ..start.identity
                },
                position: WalPosition {
                    first_lsn: lsn,
                    commit_sequence: sequence,
                },
            },
            base_slots: base,
            salt,
        }
    };
    validate_generation(start, active)?;
    let [wal_end, commit_lsn, commit_sequence] = read_fields::<3>(position);
    let boundary = if [wal_end, commit_lsn, commit_sequence] == [0; 3] {
        if active == ActiveGeneration::original(start) && slot.generation != PageGeneration::INITIAL
        {
            return Err(
                Error::Corruption("empty recovery boundary outside initial generation").into(),
            );
        }
        None
    } else {
        if slot.generation == PageGeneration::INITIAL {
            return Err(Error::Corruption("initial recovery boundary must be empty").into());
        }
        let boundary = RecoveryBoundary {
            wal_end,
            commit_lsn,
            commit_sequence,
        };
        validate_boundary(active, boundary)?;
        Some(boundary)
    };
    if slot.generation == PageGeneration::INITIAL && active != ActiveGeneration::original(start) {
        return Err(Error::Corruption("initial journal slot names a successor").into());
    }
    Ok(Some(Record {
        generation: slot.generation,
        active,
        boundary,
    }))
}

fn read_fields<const COUNT: usize>(bytes: &[u8]) -> [u64; COUNT] {
    let fields =
        <&[[u8; 8]; COUNT]>::try_from(bytes.as_chunks::<8>().0).expect("fixed journal fields");
    fields.map(u64::from_le_bytes)
}

fn validate_generation(original: WalStart, active: ActiveGeneration) -> Result<(), Error> {
    if active == ActiveGeneration::original(original) {
        return Ok(());
    }
    active.start.validate()?;
    if active.start.identity.database_id != original.identity.database_id
        || active.start.identity.epoch <= original.identity.epoch
        || active.start.position.first_lsn <= original.position.first_lsn
        || active.start.position.commit_sequence <= original.position.commit_sequence
        || !(2..=MAX_FILE_PAGES).contains(&active.base_slots)
    {
        return Err(Error::Corruption("invalid active WAL generation"));
    }
    Ok(())
}

fn is_successor(older: Record, newer: ActiveGeneration) -> bool {
    older.boundary.is_some_and(|last| {
        older.active.start.identity.epoch.checked_add(1) == Some(newer.start.identity.epoch)
            && last.commit_lsn.checked_add(1) == Some(newer.start.position.first_lsn)
            && last.commit_sequence.checked_add(1) == Some(newer.start.position.commit_sequence)
            && newer.base_slots >= older.active.base_slots.max(2)
    })
}

fn choose_record(left: Option<Record>, right: Option<Record>) -> Result<Record, Error> {
    match (left, right) {
        (None, None) => Err(Error::Corruption("no valid recovery journal slot")),
        (Some(record), None) | (None, Some(record)) => Ok(record),
        (Some(left), Some(right)) => {
            let (older, newer) = if left.generation < right.generation {
                (left, right)
            } else {
                (right, left)
            };
            let valid_order = if newer.active == older.active {
                newer
                    .boundary
                    .is_some_and(|newer| older.boundary.is_none_or(|older| follows(newer, older)))
            } else {
                newer.boundary.is_none() && is_successor(older, newer.active)
            };
            if older.generation.checked_next() != Some(newer.generation) || !valid_order {
                return Err(Error::Corruption("recovery journal slots disagree"));
            }
            Ok(newer)
        }
    }
}

fn validate_boundary(active: ActiveGeneration, boundary: RecoveryBoundary) -> Result<(), Error> {
    let start = active.start;
    if boundary.wal_end <= log_header_size(active.salt.is_some()) as u64
        || boundary.wal_end > i64::MAX as u64
        || boundary.commit_lsn <= start.position.first_lsn
        || boundary.commit_sequence < start.position.commit_sequence
    {
        return Err(Error::Corruption("invalid recovery boundary position"));
    }
    Ok(())
}

fn follows(newer: RecoveryBoundary, older: RecoveryBoundary) -> bool {
    newer.wal_end > older.wal_end
        && newer.commit_lsn > older.commit_lsn
        && newer.commit_sequence > older.commit_sequence
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{file_pages::tests::TempFile, format::PAGE_SIZE};
    use std::{
        fs,
        io::{Seek, SeekFrom, Write},
    };

    #[cfg(all(windows, feature = "windows-direct-journal"))]
    #[test]
    fn direct_journal_can_reopen_and_uses_existing_slot_layout() {
        let temp = TempFile::new();
        let mut journal = RecoveryJournal::create(&temp.path, START).unwrap();
        assert!(journal.store.uses_direct_writes());
        let boundary = RecoveryBoundary {
            wal_end: 9_000,
            commit_lsn: START.position.first_lsn + 1,
            commit_sequence: START.position.commit_sequence,
        };
        journal.advance(boundary).unwrap();
        drop(journal);

        let buffered = FilePageStore::open(&temp.path).unwrap();
        let binding = encode_generation_header(START, JOURNAL_MAGIC).unwrap();
        let slot = PageId::new(3).unwrap();
        let record = decode_record(&buffered.read_image(slot).unwrap(), START, slot, &binding)
            .unwrap()
            .unwrap();
        assert_eq!(record.boundary, Some(boundary));
        drop(buffered);

        let mut journal = RecoveryJournal::open(&temp.path, START).unwrap();
        assert!(journal.store.uses_direct_writes());
        assert_eq!(journal.current().unwrap(), Some(boundary));
        journal.advance(boundary).unwrap();
    }

    const START: WalStart = WalStart {
        identity: WalIdentity {
            database_id: [5; 16],
            epoch: 7,
        },
        position: WalPosition {
            first_lsn: 10,
            commit_sequence: 4,
        },
    };
    const FIRST: RecoveryBoundary = RecoveryBoundary {
        wal_end: 8400,
        commit_lsn: 11,
        commit_sequence: 4,
    };
    const SECOND: RecoveryBoundary = RecoveryBoundary {
        wal_end: 16700,
        commit_lsn: 13,
        commit_sequence: 5,
    };

    #[test]
    fn boundary_is_empty_initially_and_survives_reopen() {
        let temp = TempFile::new();
        let mut journal = RecoveryJournal::create(&temp.path, START).unwrap();
        assert_eq!(journal.current().unwrap(), None);
        journal.advance(FIRST).unwrap();
        journal.advance(SECOND).unwrap();
        drop(journal);

        let mut journal = RecoveryJournal::open(&temp.path, START).unwrap();
        assert_eq!(journal.current().unwrap(), Some(SECOND));
        assert!(matches!(
            journal.advance(FIRST),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
        journal.advance(SECOND).unwrap();
        drop(journal);
        assert_eq!(
            RecoveryJournal::open(&temp.path, START)
                .unwrap()
                .current()
                .unwrap(),
            Some(SECOND)
        );
        assert!(
            RecoveryJournal::open(
                &temp.path,
                WalStart {
                    identity: WalIdentity {
                        epoch: 8,
                        ..START.identity
                    },
                    ..START
                }
            )
            .is_err()
        );
    }

    #[test]
    fn interrupted_update_preserves_the_preceding_boundary() {
        let temp = TempFile::new();
        let mut journal = RecoveryJournal::create(&temp.path, START).unwrap();
        journal.advance(FIRST).unwrap();
        drop(journal);

        let replacement =
            encode_record(START, PageGeneration::new(3).unwrap(), Some(SECOND)).unwrap();
        let mut file = fs::OpenOptions::new().write(true).open(&temp.path).unwrap();
        file.seek(SeekFrom::Start(PAGE_SIZE as u64)).unwrap();
        file.write_all(&replacement[..64]).unwrap();
        file.sync_all().unwrap();
        drop(file);

        let mut journal = RecoveryJournal::open(&temp.path, START).unwrap();
        assert_eq!(journal.current().unwrap(), Some(FIRST));
        journal.advance(SECOND).unwrap();
        drop(journal);
        assert_eq!(
            RecoveryJournal::open(&temp.path, START)
                .unwrap()
                .current()
                .unwrap(),
            Some(SECOND)
        );
    }

    #[test]
    fn recorded_boundary_rejects_an_older_valid_wal_prefix() {
        use crate::{format::encode_page, wal::PageFrame, wal_file::WalFile};

        let log = TempFile::new();
        let boundary_file = TempFile::new();
        let id = PageId::new(2).unwrap();
        let image = encode_page(id, PageGeneration::INITIAL, b"page").unwrap();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&log.path, START).unwrap();
        wal.append(1, &pages).unwrap();
        drop(wal);
        let older_log = fs::read(&log.path).unwrap();

        let mut wal = WalFile::open(&log.path, START).unwrap();
        let (commit, boundary) = wal.append_with_boundary(2, &pages).unwrap();
        drop(wal);
        assert_eq!(boundary.wal_end, fs::metadata(&log.path).unwrap().len());
        assert_eq!(boundary.commit_lsn, commit.first_lsn + 1);
        assert_eq!(boundary.commit_sequence, commit.commit_sequence);
        let mut journal = RecoveryJournal::create(&boundary_file.path, START).unwrap();
        journal.advance(boundary).unwrap();

        let expected = journal.current().unwrap().unwrap();
        drop(WalFile::open_with_boundary(&log.path, START, expected).unwrap());
        let wrong_position = RecoveryBoundary {
            commit_lsn: expected.commit_lsn - 1,
            ..expected
        };
        assert!(WalFile::open_with_boundary(&log.path, START, wrong_position).is_err());

        fs::write(&log.path, &older_log).unwrap();
        drop(WalFile::open(&log.path, START).unwrap());
        assert!(WalFile::open_with_boundary(&log.path, START, expected).is_err());
        assert_eq!(fs::read(&log.path).unwrap(), older_log);
    }

    #[test]
    fn valid_slots_with_conflicting_generations_are_rejected() {
        let temp = TempFile::new();
        let mut journal = RecoveryJournal::create(&temp.path, START).unwrap();
        journal.advance(FIRST).unwrap();
        drop(journal);

        let mut store = FilePageStore::open(&temp.path).unwrap();
        let image = encode_record(START, PageGeneration::new(5).unwrap(), Some(SECOND)).unwrap();
        store.write_image(PageId::new(2).unwrap(), &image).unwrap();
        store.sync().unwrap();
        drop(store);
        assert!(matches!(
            RecoveryJournal::open(&temp.path, START),
            Err(FilePageError::Storage(Error::Corruption(_)))
        ));
    }
}
