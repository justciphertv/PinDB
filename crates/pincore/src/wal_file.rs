// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! An exclusive, append-only file for one prototype WAL generation.

use std::{
    fmt,
    fs::{File, TryLockError},
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
};

use pindb_types::Error;

use crate::{
    format::crc32c,
    wal::{
        BatchMetadata, BatchRead, DecodedBatch, HEADER_SIZE as BATCH_HEADER_SIZE, PageFrame,
        WalIdentity, decode_batch, decode_batch_header, encode_batch,
    },
};

const FILE_MAGIC: &[u8; 4] = b"PNWL";
const FILE_VERSION: u16 = 1;
const FILE_HEADER_SIZE: usize = 52;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalPosition {
    pub first_lsn: u64,
    pub commit_sequence: u64,
}

/// Identity and initial position supplied from outside the WAL file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalStart {
    pub identity: WalIdentity,
    pub position: WalPosition,
}

impl WalStart {
    pub(crate) fn validate(self) -> Result<(), Error> {
        if self.identity.database_id == [0; 16]
            || self.identity.epoch == 0
            || self.position.first_lsn == 0
            || self.position.commit_sequence == 0
        {
            return Err(Error::Corruption(
                "zero WAL generation identity or position",
            ));
        }
        Ok(())
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum WalFileError {
    Io(io::Error),
    Format(Error),
    Busy,
    IncompleteTail {
        offset: u64,
    },
    /// An append transfer or sync failed, so the batch may be present.
    CommitUnknown(io::Error),
    NeedsReopen,
}

impl fmt::Display for WalFileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "WAL file I/O failed: {error}"),
            Self::Format(error) => error.fmt(formatter),
            Self::Busy => formatter.write_str("WAL file is locked by another handle"),
            Self::IncompleteTail { offset } => {
                write!(formatter, "incomplete WAL record at byte {offset}")
            }
            Self::CommitUnknown(error) => {
                write!(formatter, "WAL commit outcome is unknown: {error}")
            }
            Self::NeedsReopen => {
                formatter.write_str("WAL file must be reopened after an ambiguous commit")
            }
        }
    }
}

impl std::error::Error for WalFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) | Self::CommitUnknown(error) => Some(error),
            Self::Format(error) => Some(error),
            Self::Busy | Self::IncompleteTail { .. } | Self::NeedsReopen => None,
        }
    }
}

impl From<io::Error> for WalFileError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<Error> for WalFileError {
    fn from(error: Error) -> Self {
        Self::Format(error)
    }
}

pub struct WalFile {
    file: File,
    state: WalState,
}

impl WalFile {
    /// Creates a new locked WAL file and syncs the generation header.
    pub fn create(path: impl AsRef<Path>, start: WalStart) -> Result<Self, WalFileError> {
        let header = encode_file_header(start)?;
        let mut file = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;
        lock(&file)?;
        file.write_all(&header)?;
        file.sync_all()?;
        Ok(Self {
            file,
            state: WalState::new(start),
        })
    }

    /// Validates the expected generation and every batch before permitting
    /// appends. An incomplete tail is reported without modifying the file.
    pub fn open(path: impl AsRef<Path>, expected: WalStart) -> Result<Self, WalFileError> {
        Self::open_with(path, expected, |_| Ok(()))
    }

    pub(crate) fn open_with<E: From<WalFileError>>(
        path: impl AsRef<Path>,
        expected: WalStart,
        visit: impl FnMut(DecodedBatch<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        let mut file = File::options()
            .read(true)
            .write(true)
            .open(path)
            .map_err(WalFileError::from)?;
        lock(&file)?;
        let state = WalState::scan(&mut file, expected, visit)?;
        Ok(Self { file, state })
    }

    pub(crate) fn visit_batches<E: From<WalFileError>>(
        &mut self,
        expected: WalStart,
        visit: impl FnMut(DecodedBatch<'_>) -> Result<(), E>,
    ) -> Result<(), E> {
        self.file
            .seek(SeekFrom::Start(0))
            .map_err(WalFileError::from)?;
        WalState::scan(&mut self.file, expected, visit)?;
        Ok(())
    }

    /// The next position when the writer is usable and the sequence can advance.
    pub fn next_position(&self) -> Option<WalPosition> {
        if self.state.needs_reopen {
            None
        } else {
            self.state.next
        }
    }

    /// Appends and syncs one batch before returning its assigned metadata.
    pub fn append(
        &mut self,
        transaction_id: u64,
        pages: &[PageFrame<'_>],
    ) -> Result<BatchMetadata, WalFileError> {
        self.state
            .append(&mut self.file, transaction_id, pages, |file| {
                file.sync_all()
            })
    }
}

fn lock(file: &File) -> Result<(), WalFileError> {
    match file.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Err(WalFileError::Busy),
        Err(TryLockError::Error(error)) => return Err(error.into()),
    }
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "WAL needs a regular file").into());
    }
    Ok(())
}

struct WalState {
    identity: WalIdentity,
    next: Option<WalPosition>,
    end: u64,
    needs_reopen: bool,
}

impl WalState {
    fn new(start: WalStart) -> Self {
        Self {
            identity: start.identity,
            next: Some(start.position),
            end: FILE_HEADER_SIZE as u64,
            needs_reopen: false,
        }
    }

    fn scan<E: From<WalFileError>>(
        source: &mut impl Read,
        expected: WalStart,
        mut visit: impl FnMut(DecodedBatch<'_>) -> Result<(), E>,
    ) -> Result<Self, E> {
        let expected_header = encode_file_header(expected).map_err(WalFileError::from)?;
        let mut header = [0; FILE_HEADER_SIZE];
        if read_up_to(source, &mut header).map_err(WalFileError::from)? != header.len() {
            return Err(WalFileError::IncompleteTail { offset: 0 }.into());
        }
        if header != expected_header {
            return Err(
                WalFileError::Format(Error::Corruption("WAL generation header mismatch")).into(),
            );
        }

        let mut state = Self::new(expected);
        let mut bytes = Vec::new();
        loop {
            let mut header = [0; BATCH_HEADER_SIZE];
            let read = read_up_to(source, &mut header).map_err(WalFileError::from)?;
            if read == 0 {
                return Ok(state);
            }
            if read < header.len() {
                decode_batch(&header[..read], state.identity).map_err(WalFileError::from)?;
                return Err(WalFileError::IncompleteTail { offset: state.end }.into());
            }
            let (metadata, length) =
                decode_batch_header(&header, state.identity).map_err(WalFileError::from)?;
            let position = WalPosition {
                first_lsn: metadata.first_lsn,
                commit_sequence: metadata.commit_sequence,
            };
            if state.next != Some(position) {
                return Err(WalFileError::Format(Error::Corruption(
                    "WAL batch position is out of order",
                ))
                .into());
            }

            let end = file_end(state.end, length).map_err(WalFileError::from)?;
            bytes
                .try_reserve_exact(length.saturating_sub(bytes.len()))
                .map_err(|_| WalFileError::Format(Error::LimitExceeded))?;
            bytes.resize(length, 0);
            bytes[..header.len()].copy_from_slice(&header);
            let read = header.len()
                + read_up_to(source, &mut bytes[header.len()..]).map_err(WalFileError::from)?;
            let BatchRead::Complete(batch) =
                decode_batch(&bytes[..read], state.identity).map_err(WalFileError::from)?
            else {
                return Err(WalFileError::IncompleteTail { offset: state.end }.into());
            };
            state.next = following_position(batch.commit_lsn(), position.commit_sequence);
            visit(batch)?;
            state.end = end;
        }
    }

    fn append<T: Write + Seek>(
        &mut self,
        file: &mut T,
        transaction_id: u64,
        pages: &[PageFrame<'_>],
        sync: impl FnOnce(&mut T) -> io::Result<()>,
    ) -> Result<BatchMetadata, WalFileError> {
        if self.needs_reopen {
            return Err(WalFileError::NeedsReopen);
        }
        let position = self.next.ok_or(Error::LimitExceeded)?;
        let commit_lsn = position
            .first_lsn
            .checked_add(pages.len() as u64)
            .ok_or(Error::LimitExceeded)?;
        let metadata = BatchMetadata {
            identity: self.identity,
            transaction_id,
            commit_sequence: position.commit_sequence,
            first_lsn: position.first_lsn,
        };
        let bytes = encode_batch(metadata, pages)?;
        let end = file_end(self.end, bytes.len())?;

        file.seek(SeekFrom::Start(self.end))?;
        if let Err(error) = file.write_all(&bytes).and_then(|()| sync(file)) {
            self.needs_reopen = true;
            return Err(WalFileError::CommitUnknown(error));
        }
        self.end = end;
        self.next = following_position(commit_lsn, position.commit_sequence);
        Ok(metadata)
    }
}

fn encode_file_header(start: WalStart) -> Result<[u8; FILE_HEADER_SIZE], Error> {
    encode_generation_header(start, FILE_MAGIC)
}

pub(crate) fn encode_generation_header(
    start: WalStart,
    magic: &[u8; 4],
) -> Result<[u8; FILE_HEADER_SIZE], Error> {
    start.validate()?;
    let mut header = [0; FILE_HEADER_SIZE];
    header[..4].copy_from_slice(magic);
    header[4..6].copy_from_slice(&FILE_VERSION.to_le_bytes());
    header[8..24].copy_from_slice(&start.identity.database_id);
    header[24..32].copy_from_slice(&start.identity.epoch.to_le_bytes());
    header[32..40].copy_from_slice(&start.position.first_lsn.to_le_bytes());
    header[40..48].copy_from_slice(&start.position.commit_sequence.to_le_bytes());
    let checksum = crc32c(&header[..48]);
    header[48..].copy_from_slice(&checksum.to_le_bytes());
    Ok(header)
}

fn following_position(commit_lsn: u64, commit_sequence: u64) -> Option<WalPosition> {
    Some(WalPosition {
        first_lsn: commit_lsn.checked_add(1)?,
        commit_sequence: commit_sequence.checked_add(1)?,
    })
}

fn file_end(start: u64, length: usize) -> Result<u64, Error> {
    start
        .checked_add(length as u64)
        .filter(|&end| end <= i64::MAX as u64)
        .ok_or(Error::LimitExceeded)
}

/// Fills a bounded buffer or returns the number of bytes before EOF.
fn read_up_to(source: &mut impl Read, bytes: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < bytes.len() {
        match source.read(&mut bytes[filled..]) {
            Ok(0) => break,
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pindb_types::{PageGeneration, PageId};
    use std::{fs, io::Cursor};

    use crate::{file_pages::tests::TempFile, format::encode_page};

    const START: WalStart = WalStart {
        identity: WalIdentity {
            database_id: [3; 16],
            epoch: 7,
        },
        position: WalPosition {
            first_lsn: 21,
            commit_sequence: 8,
        },
    };

    fn image() -> (PageId, crate::format::PageImage) {
        let id = PageId::new(1).unwrap();
        (
            id,
            encode_page(id, PageGeneration::INITIAL, b"page").unwrap(),
        )
    }

    #[test]
    fn append_and_reopen_preserve_the_next_commit_position() {
        let temp = TempFile::new();
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, START).unwrap();
        assert!(matches!(
            WalFile::open(&temp.path, START),
            Err(WalFileError::Busy)
        ));
        let first = wal.append(14, &pages).unwrap();
        assert_eq!(first.first_lsn, 21);
        assert_eq!(first.commit_sequence, 8);
        assert_eq!(
            wal.next_position(),
            Some(WalPosition {
                first_lsn: 23,
                commit_sequence: 9
            })
        );
        drop(wal);

        let mut wal = WalFile::open(&temp.path, START).unwrap();
        let second = wal.append(9, &pages).unwrap();
        assert_eq!(second.first_lsn, 23);
        assert_eq!(second.commit_sequence, 9);
        drop(wal);
        let wal = WalFile::open(&temp.path, START).unwrap();
        assert_eq!(
            wal.next_position(),
            Some(WalPosition {
                first_lsn: 25,
                commit_sequence: 10
            })
        );
    }

    #[test]
    fn reopen_rejects_wrong_start_incomplete_tail_and_valid_out_of_order_batch() {
        let temp = TempFile::new();
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, START).unwrap();
        let first = wal.append(2, &pages).unwrap();
        drop(wal);
        let wrong = WalStart {
            position: WalPosition {
                first_lsn: 22,
                ..START.position
            },
            ..START
        };
        assert!(matches!(
            WalFile::open(&temp.path, wrong),
            Err(WalFileError::Format(Error::Corruption(_)))
        ));

        let good = fs::read(&temp.path).unwrap();
        let mut partial = good.clone();
        partial.extend_from_slice(b"PNW");
        fs::write(&temp.path, &partial).unwrap();
        assert!(
            matches!(WalFile::open(&temp.path, START), Err(WalFileError::IncompleteTail { offset }) if offset == good.len() as u64)
        );
        assert_eq!(fs::read(&temp.path).unwrap(), partial);

        let mut duplicate = good;
        duplicate.extend_from_slice(&encode_batch(first, &pages).unwrap());
        fs::write(&temp.path, &duplicate).unwrap();
        assert!(matches!(
            WalFile::open(&temp.path, START),
            Err(WalFileError::Format(Error::Corruption(_)))
        ));
    }

    #[test]
    fn partial_append_poisoning_keeps_the_untrusted_tail() {
        struct CutWrite {
            bytes: Cursor<Vec<u8>>,
            budget: usize,
        }

        impl Seek for CutWrite {
            fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
                self.bytes.seek(position)
            }
        }

        impl Write for CutWrite {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                if self.budget == 0 {
                    return Err(io::Error::other("injected partial write"));
                }
                let length = bytes.len().min(self.budget);
                let written = self.bytes.write(&bytes[..length])?;
                self.budget -= written;
                Ok(written)
            }

            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut file = CutWrite {
            bytes: Cursor::new(encode_file_header(START).unwrap().to_vec()),
            budget: BATCH_HEADER_SIZE + 17,
        };
        let mut state = WalState::new(START);
        assert!(matches!(
            state.append(&mut file, 0, &pages, |_| panic!(
                "invalid batch tried to sync"
            )),
            Err(WalFileError::Format(Error::Corruption(_)))
        ));
        assert_eq!(file.bytes.get_ref().len(), FILE_HEADER_SIZE);
        assert!(matches!(
            state.append(&mut file, 3, &pages, |_| panic!(
                "partial batch tried to sync"
            )),
            Err(WalFileError::CommitUnknown(_))
        ));
        assert_eq!(state.next, Some(START.position));
        assert!(matches!(
            state.append(&mut file, 4, &pages, |_| panic!(
                "poisoned writer tried to sync"
            )),
            Err(WalFileError::NeedsReopen)
        ));
        assert_eq!(
            file.bytes.get_ref().len(),
            FILE_HEADER_SIZE + BATCH_HEADER_SIZE + 17
        );
        file.bytes.set_position(0);
        assert!(matches!(
            WalState::scan(&mut file.bytes, START, |_| Ok::<_, WalFileError>(())),
            Err(WalFileError::IncompleteTail { offset }) if offset == FILE_HEADER_SIZE as u64
        ));
    }

    #[test]
    fn final_representable_commit_reopens_with_exhausted_position() {
        let temp = TempFile::new();
        let start = WalStart {
            position: WalPosition {
                first_lsn: u64::MAX - 1,
                commit_sequence: u64::MAX,
            },
            ..START
        };
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut wal = WalFile::create(&temp.path, start).unwrap();
        wal.append(1, &pages).unwrap();
        assert_eq!(wal.next_position(), None);
        assert!(matches!(
            wal.append(2, &pages),
            Err(WalFileError::Format(Error::LimitExceeded))
        ));
        drop(wal);
        assert_eq!(
            WalFile::open(&temp.path, start).unwrap().next_position(),
            None
        );
    }

    #[test]
    fn failed_sync_leaves_an_unknown_commit_and_blocks_the_writer() {
        let (id, image) = image();
        let pages = [PageFrame { id, image: &image }];
        let mut file = Cursor::new(encode_file_header(START).unwrap().to_vec());
        let mut state = WalState::new(START);
        assert!(matches!(
            state.append(&mut file, 3, &pages, |_| Err(io::Error::other(
                "injected sync error"
            ))),
            Err(WalFileError::CommitUnknown(_))
        ));
        assert!(matches!(
            state.append(&mut file, 4, &pages, |_| panic!(
                "poisoned writer tried to sync"
            )),
            Err(WalFileError::NeedsReopen)
        ));
        file.set_position(0);
        let reopened = WalState::scan(&mut file, START, |_| Ok::<_, WalFileError>(())).unwrap();
        assert_eq!(
            reopened.next,
            Some(WalPosition {
                first_lsn: 23,
                commit_sequence: 9
            })
        );
    }
}
