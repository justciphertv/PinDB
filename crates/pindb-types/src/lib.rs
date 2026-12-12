// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Shared storage identifiers and error categories.

use std::{fmt, num::NonZeroU64};

/// A one-based page identifier. Zero is reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PageId(NonZeroU64);

impl PageId {
    pub fn new(value: u64) -> Option<Self> {
        NonZeroU64::new(value).map(Self)
    }

    pub const fn get(self) -> u64 {
        self.0.get()
    }

    /// Converts the identifier to a zero-based index when it fits this platform.
    pub fn index(self) -> Option<usize> {
        usize::try_from(self.get() - 1).ok()
    }
}

/// A nonzero allocation generation, independent of modifications to a page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PageGeneration(NonZeroU64);

impl PageGeneration {
    pub const INITIAL: Self = Self(NonZeroU64::MIN);

    pub fn new(value: u64) -> Option<Self> {
        NonZeroU64::new(value).map(Self)
    }

    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// Structured errors shared by the prototype storage components.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    Corruption(&'static str),
    UnsupportedFormat(u16),
    PageNotFound(PageId),
    LimitExceeded,
    /// A record does not fit in the free space of a page, even after compaction.
    PageFull,
    /// A slot index is outside the slot directory of a page.
    SlotOutOfRange(usize),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Corruption(reason) => write!(formatter, "corrupt storage ({reason})"),
            Self::UnsupportedFormat(version) => {
                write!(formatter, "unsupported storage format {version}")
            }
            Self::PageNotFound(id) => write!(formatter, "page {} does not exist", id.get()),
            Self::LimitExceeded => formatter.write_str("storage resource limit exceeded"),
            Self::PageFull => formatter.write_str("record does not fit in page"),
            Self::SlotOutOfRange(slot) => write!(formatter, "slot {slot} is out of range"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::PageId;

    #[test]
    fn page_ids_reject_zero_and_map_to_dense_indices() {
        assert!(PageId::new(0).is_none());
        assert_eq!(PageId::new(1).unwrap().index(), Some(0));
        assert_eq!(PageId::new(2).unwrap().get(), 2);
        assert_eq!(
            PageId::new(u64::MAX).unwrap().index(),
            usize::try_from(u64::MAX - 1).ok()
        );
    }
}
