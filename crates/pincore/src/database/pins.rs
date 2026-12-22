// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{
    collections::BTreeMap,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicUsize, Ordering},
    },
};

use crate::file_pages::FilePageError;

use super::DatabaseError;

const MAX_SHARDS: usize = 32;
static NEXT_SHARD: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static PREFERRED_SHARD: usize = NEXT_SHARD.fetch_add(1, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
pub(super) struct Pin {
    shard: usize,
    pub(super) sequence: u64,
    pub(super) pages: usize,
    write: bool,
}

#[derive(Default)]
pub(super) struct ActivePins {
    pub(super) readers: usize,
    pub(super) writers: usize,
    pub(super) oldest: Option<u64>,
}

// Each shard owns its portion of the global limit. A thread can use any
// shard with space, so a skewed distribution never strands capacity.
pub(super) struct Pins {
    shards: Box<[ShardLock]>,
}

#[repr(align(64))]
struct ShardLock(Mutex<Shard>);

struct Shard {
    sequence: u64,
    pages: usize,
    paused: bool,
    capacity: usize,
    readers: usize,
    writers: usize,
    current_pins: usize,
    older_pins: BTreeMap<u64, usize>,
}

impl Shard {
    fn oldest(&self) -> Option<u64> {
        self.older_pins
            .first_key_value()
            .map(|(&sequence, _)| sequence)
            .or_else(|| (self.current_pins != 0).then_some(self.sequence))
    }

    fn enter(
        &mut self,
        index: usize,
        write: bool,
        is_open: &impl Fn() -> bool,
    ) -> Result<Option<Pin>, DatabaseError> {
        if !is_open() {
            return Err(DatabaseError::Closed);
        }
        if self.paused {
            return Err(DatabaseError::SnapshotBusy);
        }
        if self.readers + self.writers == self.capacity {
            return Ok(None);
        }
        if write {
            self.writers += 1;
        } else {
            self.readers += 1;
        }
        self.current_pins += 1;
        Ok(Some(Pin {
            shard: index,
            sequence: self.sequence,
            pages: self.pages,
            write,
        }))
    }
}

impl Pins {
    pub(super) fn new(capacity: usize, sequence: u64, pages: usize) -> Self {
        let count = capacity.min(MAX_SHARDS);
        Self {
            shards: (0..count)
                .map(|index| {
                    ShardLock(Mutex::new(Shard {
                        sequence,
                        pages,
                        paused: false,
                        capacity: capacity / count + usize::from(index < capacity % count),
                        readers: 0,
                        writers: 0,
                        current_pins: 0,
                        older_pins: BTreeMap::new(),
                    }))
                })
                .collect(),
        }
    }

    pub(super) fn enter(
        &self,
        write: bool,
        is_open: impl Fn() -> bool,
    ) -> Result<Pin, DatabaseError> {
        let start = PREFERRED_SHARD.with(|index| index % self.shards.len());
        for offset in 0..self.shards.len() {
            let index = (start + offset) % self.shards.len();
            if let Some(pin) = self.lock(index)?.enter(index, write, &is_open)? {
                return Ok(pin);
            }
        }

        // A shard can free up while the probes run. Confirm the limit from
        // one coherent view before rejecting the transaction.
        for (index, shard) in self.lock_all()?.iter_mut().enumerate() {
            if let Some(pin) = shard.enter(index, write, &is_open)? {
                return Ok(pin);
            }
        }
        Err(DatabaseError::TransactionLimit)
    }

    /// Returns true when removing a boundary can advance reclamation.
    pub(super) fn leave(&self, pin: Pin) -> Result<bool, FilePageError> {
        let mut shard = self.lock(pin.shard)?;
        if pin.write {
            shard.writers -= 1;
        } else {
            shard.readers -= 1;
        }
        if pin.sequence == shard.sequence {
            shard.current_pins -= 1;
            return Ok(false);
        }
        let count = shard
            .older_pins
            .get_mut(&pin.sequence)
            .expect("registered snapshot");
        *count -= 1;
        if *count != 0 {
            return Ok(false);
        }
        shard.older_pins.remove(&pin.sequence);
        Ok(true)
    }

    /// The caller holds the history gate. New registrations cannot
    /// introduce a sequence below the current published boundary.
    pub(super) fn oldest(&self, published: u64) -> Result<u64, FilePageError> {
        let mut oldest = published;
        for index in 0..self.shards.len() {
            if let Some(sequence) = self.lock(index)?.oldest() {
                oldest = oldest.min(sequence);
            }
        }
        Ok(oldest)
    }

    /// Every live snapshot sequence, with repeats (profiling only).
    #[cfg(feature = "staging-profile")]
    pub(super) fn sequences(&self) -> Result<Vec<u64>, FilePageError> {
        let mut result = Vec::new();
        for shard in self.lock_all()?.iter() {
            for (&sequence, &count) in &shard.older_pins {
                result.extend(std::iter::repeat_n(sequence, count));
            }
            result.extend(std::iter::repeat_n(shard.sequence, shard.current_pins));
        }
        Ok(result)
    }

    pub(super) fn stats(&self) -> Result<ActivePins, FilePageError> {
        let mut result = ActivePins::default();
        for shard in self.lock_all()?.iter() {
            result.readers += shard.readers;
            result.writers += shard.writers;
            if let Some(sequence) = shard.oldest() {
                result.oldest = Some(
                    result
                        .oldest
                        .map_or(sequence, |oldest| oldest.min(sequence)),
                );
            }
        }
        Ok(result)
    }

    pub(super) fn pause_if_owned(&self, group_pins: usize) -> Result<bool, FilePageError> {
        let mut shards = self.lock_all()?;
        if count(&shards) != group_pins {
            return Ok(false);
        }
        for shard in &mut shards {
            shard.paused = true;
        }
        Ok(true)
    }

    pub(super) fn resume(&self) -> Result<(), FilePageError> {
        for shard in &mut self.lock_all()? {
            shard.paused = false;
        }
        Ok(())
    }

    /// Whether any pin does not belong to this commit group. Unless admission is paused, one
    /// can arrive as soon as this returns.
    pub(super) fn has_outside(&self, group_pins: usize) -> Result<bool, FilePageError> {
        Ok(count(&self.lock_all()?) != group_pins)
    }

    /// Return whether any pin outside this commit group could see the old boundary.
    /// Count while advancing all shards so an arriving snapshot is either counted
    /// here or starts at the new sequence.
    pub(super) fn publish(
        &self,
        sequence: u64,
        pages: usize,
        group_pins: usize,
    ) -> Result<bool, FilePageError> {
        let mut shards = self.lock_all()?;
        let pins = count(&shards);
        debug_assert!(pins >= group_pins);
        advance(&mut shards, sequence, pages);
        Ok(pins != group_pins)
    }

    /// Advances the boundary only if no pin outside this commit group exists, so that no
    /// snapshot can ever need the versions the group replaces. The caller holds the history
    /// gate and has not yet written any image: a snapshot admitted from here on starts at the
    /// new sequence and cannot resolve a page before the gate is released.
    pub(super) fn publish_if_owned(
        &self,
        sequence: u64,
        pages: usize,
        group_pins: usize,
    ) -> Result<bool, FilePageError> {
        let mut shards = self.lock_all()?;
        let owned = count(&shards) == group_pins;
        if owned {
            advance(&mut shards, sequence, pages);
        }
        Ok(owned)
    }

    fn lock(&self, index: usize) -> Result<MutexGuard<'_, Shard>, FilePageError> {
        self.shards[index]
            .0
            .lock()
            .map_err(|_| FilePageError::NeedsReopen)
    }

    fn lock_all(&self) -> Result<Vec<MutexGuard<'_, Shard>>, FilePageError> {
        (0..self.shards.len())
            .map(|index| self.lock(index))
            .collect()
    }
}

fn count(shards: &[MutexGuard<'_, Shard>]) -> usize {
    shards
        .iter()
        .map(|shard| shard.readers + shard.writers)
        .sum()
}

/// Moves every shard to a new boundary and resumes admission. The caller holds all of them and
/// does not release any until all descriptors reflect the new boundary. Otherwise later begin
/// calls could observe an older view.
fn advance(shards: &mut [MutexGuard<'_, Shard>], sequence: u64, pages: usize) {
    for shard in shards {
        debug_assert!(sequence > shard.sequence);
        // Ordinary admission changes only the current count. The
        // coordinator creates an older entry only for a live boundary.
        if shard.current_pins > 0 {
            let previous = shard.sequence;
            let count = std::mem::take(&mut shard.current_pins);
            shard.older_pins.insert(previous, count);
        }
        shard.sequence = sequence;
        shard.pages = pages;
        shard.paused = false;
    }
}
