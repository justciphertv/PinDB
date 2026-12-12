// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Commit coordination for a newly created prototype tree and WAL pair.

use std::{fmt, io, ops::Bound, path::Path};

use pindb_types::Error;

use crate::{
    btree::{BTree, Range, TreeStats},
    file_pager::{FilePager, PreparedStage, StagedPager},
    file_pages::FilePageError,
    wal::{BatchMetadata, MAX_BATCH_PAGES, PageFrame},
    wal_file::{WalFile, WalFileError, WalStart},
};

#[derive(Debug)]
#[non_exhaustive]
pub enum WalTreeError {
    Page(FilePageError),
    Wal(WalFileError),
    /// The WAL is synced, but publishing the recorded pages failed.
    RecoveryRequired {
        commit: BatchMetadata,
        source: FilePageError,
    },
}

impl fmt::Display for WalTreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Page(error) => error.fmt(formatter),
            Self::Wal(error) => error.fmt(formatter),
            Self::RecoveryRequired { commit, source } => write!(
                formatter,
                "WAL commit {} requires recovery after a page publication failure ({source})",
                commit.commit_sequence,
            ),
        }
    }
}

impl std::error::Error for WalTreeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Page(error) | Self::RecoveryRequired { source: error, .. } => Some(error),
            Self::Wal(error) => Some(error),
        }
    }
}

impl From<FilePageError> for WalTreeError {
    fn from(error: FilePageError) -> Self {
        Self::Page(error)
    }
}

impl From<WalFileError> for WalTreeError {
    fn from(error: WalFileError) -> Self {
        Self::Wal(error)
    }
}

/// Owns one tree and its write-ahead log. Creation initializes two new files.
/// Reopening an existing pair will be handled by crash recovery.
pub struct WalTree {
    tree: BTree,
    pager: FilePager,
    wal: WalFile,
}

impl WalTree {
    /// Creates two new files and syncs the empty tree and WAL header.
    /// If the second creation fails, the initialized tree file may remain.
    pub fn create(
        main_path: impl AsRef<Path>,
        wal_path: impl AsRef<Path>,
        max_pages: usize,
        start: WalStart,
    ) -> Result<Self, WalTreeError> {
        start.validate().map_err(WalFileError::from)?;
        if main_path.as_ref() == wal_path.as_ref() {
            return Err(FilePageError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "tree and WAL paths must differ",
            ))
            .into());
        }
        let (tree, mut pager) = BTree::create_file(main_path, max_pages)?;
        pager.sync()?;
        let wal = WalFile::create(wal_path, start)?;
        Ok(Self { tree, pager, wal })
    }

    pub fn get(&self, key: &[u8]) -> Result<Option<Vec<u8>>, WalTreeError> {
        Ok(self.tree.get(&self.pager, key)?)
    }

    pub fn range(
        &self,
        lower: Bound<&[u8]>,
        upper: Bound<&[u8]>,
    ) -> Result<Range<'_, FilePager>, WalTreeError> {
        Ok(self.tree.range(&self.pager, lower, upper)?)
    }

    pub fn validate(&self) -> Result<TreeStats, WalTreeError> {
        Ok(self.tree.validate(&self.pager)?)
    }

    pub fn insert(
        &mut self,
        transaction_id: u64,
        key: &[u8],
        value: &[u8],
    ) -> Result<Option<Vec<u8>>, WalTreeError> {
        self.commit_with(
            transaction_id,
            |tree, stage| tree.insert(stage, key, value),
            WalFile::append,
            FilePager::publish,
        )
    }

    pub fn delete(
        &mut self,
        transaction_id: u64,
        key: &[u8],
    ) -> Result<Option<Vec<u8>>, WalTreeError> {
        self.commit_with(
            transaction_id,
            |tree, stage| tree.delete(stage, key),
            WalFile::append,
            FilePager::publish,
        )
    }

    fn commit_with<T>(
        &mut self,
        transaction_id: u64,
        mutate: impl FnOnce(BTree, &mut StagedPager<'_>) -> Result<T, FilePageError>,
        append: impl FnOnce(&mut WalFile, u64, &[PageFrame<'_>]) -> Result<BatchMetadata, WalFileError>,
        publish: impl FnOnce(&mut FilePager, PreparedStage) -> Result<(), FilePageError>,
    ) -> Result<T, WalTreeError> {
        let mut stage = self.pager.stage(MAX_BATCH_PAGES)?;
        if transaction_id == 0 {
            return Err(WalFileError::Format(Error::Corruption("zero WAL transaction ID")).into());
        }
        let result = mutate(self.tree, &mut stage)?;
        let prepared = stage.prepare()?;
        let frames = prepared.frames();
        if frames.len() == 0 {
            return Ok(result);
        }
        let mut images = Vec::new();
        images
            .try_reserve_exact(frames.len())
            .map_err(|_| FilePageError::Storage(Error::LimitExceeded))?;
        images.extend(frames);

        let commit = match append(&mut self.wal, transaction_id, &images) {
            Ok(commit) => commit,
            Err(error) => {
                if matches!(
                    error,
                    WalFileError::CommitUnknown(_) | WalFileError::NeedsReopen
                ) {
                    self.pager.require_reopen();
                }
                return Err(error.into());
            }
        };
        drop(images);
        if let Err(source) = publish(&mut self.pager, prepared) {
            self.pager.require_reopen();
            return Err(WalTreeError::RecoveryRequired { commit, source });
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        btree::MAX_VALUE_SIZE, file_pages::tests::TempFile, wal::WalIdentity, wal_file::WalPosition,
    };
    use std::{fs, io};

    const START: WalStart = WalStart {
        identity: WalIdentity {
            database_id: [5; 16],
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    };

    #[test]
    fn committed_splits_and_reclaims_reopen_after_clean_close() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let value = [9; MAX_VALUE_SIZE];
        for key in 0..4 {
            assert_eq!(
                tree.insert(u64::from(key) + 1, &[key], &value).unwrap(),
                None
            );
        }
        assert_eq!(tree.validate().unwrap().height, 2);
        for key in 0..4 {
            assert_eq!(
                tree.delete(u64::from(key) + 5, &[key]).unwrap().as_deref(),
                Some(&value[..])
            );
        }
        let before = tree.wal.next_position();
        assert_eq!(tree.delete(20, b"missing").unwrap(), None);
        assert_eq!(tree.wal.next_position(), before);
        for key in 0..4 {
            tree.insert(u64::from(key) + 21, &[key], &value).unwrap();
        }
        drop(tree);

        let (tree, pager) = BTree::open_file(&main.path, 4).unwrap();
        assert_eq!(tree.get(&pager, &[1]).unwrap().as_deref(), Some(&value[..]));
        assert_eq!(pager.allocated_pages(), 3);
        assert_eq!(
            fs::metadata(&main.path).unwrap().len(),
            3 * crate::format::PAGE_SIZE as u64
        );
        let wal = WalFile::open(&log.path, START).unwrap();
        assert_eq!(wal.next_position().unwrap().commit_sequence, 13);
    }

    #[test]
    fn ambiguous_wal_error_never_publishes_main_pages() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let error = tree.commit_with(
            1,
            |tree, staged| tree.insert(staged, b"key", b"value"),
            |_, _, _| {
                Err(WalFileError::CommitUnknown(io::Error::other(
                    "injected WAL sync failure",
                )))
            },
            |_, _| panic!("publication ran before confirmed WAL sync"),
        );
        assert!(matches!(
            error,
            Err(WalTreeError::Wal(WalFileError::CommitUnknown(_)))
        ));
        assert!(matches!(
            tree.get(b"key"),
            Err(WalTreeError::Page(FilePageError::NeedsReopen))
        ));
        drop(tree);

        let (tree, pager) = BTree::open_file(&main.path, 4).unwrap();
        assert_eq!(tree.get(&pager, b"key").unwrap(), None);
    }

    #[test]
    fn failed_staging_leaves_the_log_and_tree_usable() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 1, START).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        for key in 0..3 {
            tree.insert(u64::from(key) + 1, &[key], &value).unwrap();
        }
        let position = tree.wal.next_position();
        assert!(matches!(
            tree.insert(4, &[3], &value),
            Err(WalTreeError::Page(FilePageError::Storage(
                Error::LimitExceeded
            )))
        ));
        assert_eq!(tree.wal.next_position(), position);
        assert_eq!(tree.get(&[3]).unwrap(), None);
        assert_eq!(tree.validate().unwrap().entries, 3);
        assert_eq!(
            tree.insert(4, &[1], b"smaller").unwrap().as_deref(),
            Some(&value[..])
        );
    }

    #[test]
    fn publication_error_reports_the_logged_commit_and_stops_reads() {
        let main = TempFile::new();
        let log = TempFile::new();
        let mut tree = WalTree::create(&main.path, &log.path, 4, START).unwrap();
        let value = [7; MAX_VALUE_SIZE];
        for key in 0..3 {
            tree.insert(u64::from(key) + 1, &[key], &value).unwrap();
        }
        let root = tree.tree.root();
        let error = tree.commit_with(
            4,
            |tree, staged| tree.insert(staged, &[3], &value),
            WalFile::append,
            |pager, prepared| {
                let mut frames = prepared.frames();
                assert_eq!(frames.len(), 3);
                let frame = frames.next().unwrap();
                assert_eq!(frame.id, root.id());
                let root_image =
                    crate::format::decode_page(frame.image, frame.id, root.generation())?;
                pager.write(root, root_image.payload)?;
                pager.sync()?;
                Err(FilePageError::Io(io::Error::other(
                    "injected main write failure",
                )))
            },
        );
        assert!(
            matches!(error, Err(WalTreeError::RecoveryRequired { commit, .. }) if commit.transaction_id == 4 && commit.commit_sequence == 4)
        );
        assert!(matches!(
            tree.get(&[0]),
            Err(WalTreeError::Page(FilePageError::NeedsReopen))
        ));
        drop(tree);

        let wal = WalFile::open(&log.path, START).unwrap();
        assert_eq!(wal.next_position().unwrap().commit_sequence, 5);
        assert!(BTree::open_file(&main.path, 4).is_err());
    }
}
