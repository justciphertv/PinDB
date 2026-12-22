// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Salted record checksums for WAL generations written over an older log.
//!
//! A reused file keeps bytes of earlier generations behind the end of the log. Sealing folds
//! a per-generation random salt into the record checksums, so none of those bytes can pass
//! for a record of the current generation. Layouts and lengths are those of the plain
//! records: [`Salt::seal`] and [`Salt::unseal`] rewrite only the checksum fields. See
//! `docs/research/WAL_SPACE_REUSE.md`.

use std::{
    fmt,
    hash::{BuildHasher, RandomState},
    io, thread,
};

use crate::{format::crc32c_extend, wal_delta, wal_v2};

pub(crate) const SALT_SIZE: usize = 16;
const CRC_SIZE: usize = 4;

/// Sixteen bytes that did not exist when the bytes being overwritten were written.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) struct Salt([u8; SALT_SIZE]);

impl fmt::Debug for Salt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Salt(..)")
    }
}

impl Salt {
    /// Draws a salt from the operating system. The standard library seeds `RandomState` from
    /// the system's random source once per thread, and panics when there is none, so a new
    /// thread gives new keys or an error. The salt is keyed-hash output under those keys.
    pub(crate) fn fresh() -> io::Result<Self> {
        let keys = thread::Builder::new()
            .name("pindb-wal-salt".into())
            .spawn(RandomState::new)?
            .join()
            .map_err(|_| io::Error::other("no random bytes for a WAL salt"))?;
        let mut bytes = [0; SALT_SIZE];
        bytes[..8].copy_from_slice(&keys.hash_one(0_u64).to_le_bytes());
        bytes[8..].copy_from_slice(&keys.hash_one(1_u64).to_le_bytes());
        Self::from_bytes(bytes).ok_or_else(|| io::Error::other("the WAL salt is zero"))
    }

    /// A zero salt is never written, so it is not accepted either.
    pub(crate) fn from_bytes(bytes: [u8; SALT_SIZE]) -> Option<Self> {
        (bytes != [0; SALT_SIZE]).then_some(Self(bytes))
    }

    pub(crate) fn bytes(&self) -> &[u8; SALT_SIZE] {
        &self.0
    }

    fn header_checksum(&self, bytes: &[u8]) -> [u8; CRC_SIZE] {
        crc32c_extend(crc32c_extend(0, &self.0[..8]), bytes).to_le_bytes()
    }

    fn body_checksum(&self, bytes: &[u8]) -> [u8; CRC_SIZE] {
        crc32c_extend(crc32c_extend(0, &self.0[8..]), bytes).to_le_bytes()
    }

    /// Replaces the checksums of one complete plain record.
    pub(crate) fn seal(&self, record: &mut [u8]) {
        assert!(
            self.try_seal(record),
            "sealing a record this process encoded"
        );
    }

    /// As [`Self::seal`], but returns false for bytes that are not a plain record.
    pub(crate) fn try_seal(&self, record: &mut [u8]) -> bool {
        let Some(layout) = Layout::of(record) else {
            return false;
        };
        let (header, rest) = record.split_at_mut(layout.header_crc);
        rest[..CRC_SIZE].copy_from_slice(&self.header_checksum(header));
        if let Some(trailer) = layout.trailer {
            let (covered, trailer) = record.split_at_mut(record.len() - trailer);
            let crc = trailer.len() - CRC_SIZE;
            trailer[crc..].copy_from_slice(&self.body_checksum(covered));
        }
        true
    }

    /// Checks a sealed record header and restores its plain checksum. False means these bytes
    /// are not a header of this generation, and leaves them alone.
    #[must_use]
    pub(crate) fn unseal_header(&self, header: &mut [u8]) -> bool {
        let Some(layout) = Layout::of(header) else {
            return false;
        };
        let (covered, crc) = header.split_at_mut(layout.header_crc);
        if crc[..CRC_SIZE] != self.header_checksum(covered) {
            return false;
        }
        crc[..CRC_SIZE].copy_from_slice(&crc32c_extend(0, covered).to_le_bytes());
        true
    }

    /// Checks the trailer of a complete record whose header was unsealed, then restores its
    /// plain checksum. False means the body or the marker is torn.
    #[must_use]
    pub(crate) fn unseal_body(&self, record: &mut [u8]) -> bool {
        let Some(layout) = Layout::of(record) else {
            return false;
        };
        let Some(trailer) = layout.trailer else {
            return true;
        };
        // The trailer covers the header as it was stored, with its salted checksum.
        let (header, rest) = record.split_at_mut(layout.header_crc);
        rest[..CRC_SIZE].copy_from_slice(&self.header_checksum(header));
        let (covered, stored) = record.split_at_mut(record.len() - trailer);
        let crc = stored.len() - CRC_SIZE;
        let intact = stored[crc..] == self.body_checksum(covered);
        let (header, rest) = record.split_at_mut(layout.header_crc);
        rest[..CRC_SIZE].copy_from_slice(&crc32c_extend(0, header).to_le_bytes());
        if intact {
            let (covered, stored) = record.split_at_mut(record.len() - trailer);
            stored[crc..].copy_from_slice(&crc32c_extend(0, covered).to_le_bytes());
        }
        intact
    }
}

/// Where a record keeps its checksums. Every trailer ends with its checksum.
struct Layout {
    header_crc: usize,
    /// Trailer bytes that the body checksum does not cover.
    trailer: Option<usize>,
}

impl Layout {
    fn of(record: &[u8]) -> Option<Self> {
        let (header_crc, trailer) = if wal_v2::is_v2(record) {
            (wal_v2::HEADER_SIZE - CRC_SIZE, Some(8))
        } else {
            match record.get(..4)? {
                magic if magic == wal_v2::MAGIC => (60, Some(8)),
                magic if magic == wal_delta::MAGIC => (60, Some(4)),
                magic if magic == crate::wal_file::CHECKPOINT_MAGIC => (60, None),
                _ => return None,
            }
        };
        // A header alone is enough: only a whole record has its trailer read.
        let smallest = header_crc + CRC_SIZE;
        (record.len() >= smallest).then_some(Self {
            header_crc,
            trailer,
        })
    }
}
