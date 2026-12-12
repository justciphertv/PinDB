// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! An independent, two-slot journal for a WAL generation's recovery boundary.
//!
//! The caller syncs the WAL before advancing this journal. On recovery it
//! must verify the stored offset and position against the same complete batch.

use std::path::Path;

use pindb_types::{Error, PageGeneration, PageId};

use crate::{
    file_pages::{FilePageError, FilePageStore},
    format::{PAGE_SIZE, PageImage, decode_slot, encode_page},
    wal_file::{FILE_HEADER_SIZE, WalStart, encode_generation_header},
};

const JOURNAL_MAGIC: &[u8; 4] = b"PNWR";
const SLOT_COUNT: u64 = 3;
const POSITION_SIZE: usize = 24;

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
}

#[derive(Clone, Copy)]
struct Record {
    generation: PageGeneration,
    boundary: Option<RecoveryBoundary>,
}

impl RecoveryJournal {
    /// Creates and syncs a journal with an empty boundary.
    pub fn create(path: impl AsRef<Path>, start: WalStart) -> Result<Self, FilePageError> {
        let binding = encode_generation_header(start, JOURNAL_MAGIC)?;
        let mut store = FilePageStore::create(path)?;
        let generation = PageGeneration::INITIAL;
        store.write(PageId::new(1).unwrap(), generation, &binding)?;
        store.write_image(
            slot_for(generation),
            &encode_record(start, generation, None)?,
        )?;
        // Reserve both fixed slots on disk before acknowledging initialization.
        store.write_image(PageId::new(3).unwrap(), &[0; PAGE_SIZE])?;
        store.sync()?;
        Ok(Self {
            store,
            start,
            active: Record {
                generation,
                boundary: None,
            },
        })
    }

    pub fn open(path: impl AsRef<Path>, start: WalStart) -> Result<Self, FilePageError> {
        let binding = encode_generation_header(start, JOURNAL_MAGIC)?;
        let mut store = FilePageStore::open(path)?;
        if store.page_count() != SLOT_COUNT {
            return Err(Error::Corruption("wrong recovery journal size").into());
        }
        if store.read(PageId::new(1).unwrap(), PageGeneration::INITIAL)? != binding {
            return Err(Error::Corruption("recovery journal binding mismatch").into());
        }
        let left = read_record(&store, start, PageId::new(2).unwrap(), &binding)?;
        let right = read_record(&store, start, PageId::new(3).unwrap(), &binding)?;
        let active = choose_record(left, right)?;
        Ok(Self {
            store,
            start,
            active,
        })
    }

    /// Returns the newest valid boundary found or recorded by this handle.
    pub fn current(&self) -> Result<Option<RecoveryBoundary>, FilePageError> {
        self.store.ensure_open()?;
        Ok(self.active.boundary)
    }

    /// Syncs a newer boundary. The caller has already synced the matching WAL
    /// batch. If the journal write or sync fails, reopen to determine its state.
    pub fn advance(&mut self, boundary: RecoveryBoundary) -> Result<(), FilePageError> {
        let previous = self.current()?;
        validate_boundary(self.start, boundary)?;
        if previous == Some(boundary) {
            // A previous opener may have observed a complete update after an
            // ambiguous sync. Sync it before acknowledging the same boundary.
            return self.store.sync();
        }
        if previous.is_some_and(|previous| !follows(boundary, previous)) {
            return Err(Error::Corruption("recovery boundary regressed").into());
        }
        let generation = self
            .active
            .generation
            .checked_next()
            .ok_or(Error::LimitExceeded)?;
        let image = encode_record(self.start, generation, Some(boundary))?;
        let result = self
            .store
            .write_image(slot_for(generation), &image)
            .and_then(|()| self.store.sync());
        if let Err(error) = result {
            self.store.require_reopen();
            return Err(error);
        }
        self.active = Record {
            generation,
            boundary: Some(boundary),
        };
        Ok(())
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
    let mut payload = [0; FILE_HEADER_SIZE + POSITION_SIZE];
    let (binding, position) = payload.split_at_mut(FILE_HEADER_SIZE);
    binding.copy_from_slice(&encode_generation_header(start, JOURNAL_MAGIC)?);
    if let Some(boundary) = boundary {
        validate_boundary(start, boundary)?;
        position[..8].copy_from_slice(&boundary.wal_end.to_le_bytes());
        position[8..16].copy_from_slice(&boundary.commit_lsn.to_le_bytes());
        position[16..].copy_from_slice(&boundary.commit_sequence.to_le_bytes());
    }
    encode_page(slot_for(generation), generation, &payload)
}

fn read_record(
    store: &FilePageStore,
    start: WalStart,
    id: PageId,
    expected: &[u8; FILE_HEADER_SIZE],
) -> Result<Option<Record>, FilePageError> {
    let image = store.read_image(id)?;
    let Ok(slot) = decode_slot(&image, id) else {
        // A blank slot or a torn write leaves no candidate at this location.
        return Ok(None);
    };
    let payload = slot
        .payload
        .ok_or(Error::Corruption("free recovery journal slot"))?;
    if slot_for(slot.generation) != id || payload.len() != FILE_HEADER_SIZE + POSITION_SIZE {
        return Err(Error::Corruption("invalid recovery journal record layout").into());
    }
    let (binding, position) = payload.split_at(FILE_HEADER_SIZE);
    if binding != expected {
        return Err(Error::Corruption("recovery journal slot binding mismatch").into());
    }
    let boundary = if slot.generation == PageGeneration::INITIAL {
        if position != [0; POSITION_SIZE] {
            return Err(Error::Corruption("initial recovery boundary must be empty").into());
        }
        None
    } else {
        let [end, lsn, sequence] = <&[[u8; 8]; 3]>::try_from(position.as_chunks::<8>().0)
            .expect("fixed recovery boundary fields");
        let boundary = RecoveryBoundary {
            wal_end: u64::from_le_bytes(*end),
            commit_lsn: u64::from_le_bytes(*lsn),
            commit_sequence: u64::from_le_bytes(*sequence),
        };
        validate_boundary(start, boundary)?;
        Some(boundary)
    };
    Ok(Some(Record {
        generation: slot.generation,
        boundary,
    }))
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
            let valid_order = newer
                .boundary
                .is_some_and(|newer| older.boundary.is_none_or(|older| follows(newer, older)));
            if older.generation.checked_next() != Some(newer.generation) || !valid_order {
                return Err(Error::Corruption("recovery journal slots disagree"));
            }
            Ok(newer)
        }
    }
}

fn validate_boundary(start: WalStart, boundary: RecoveryBoundary) -> Result<(), Error> {
    if boundary.wal_end <= FILE_HEADER_SIZE as u64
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
    use crate::{
        file_pages::tests::TempFile, format::PAGE_SIZE, wal::WalIdentity, wal_file::WalPosition,
    };
    use std::{
        fs,
        io::{Seek, SeekFrom, Write},
    };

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
