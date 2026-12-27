// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! A transaction's private write overlay: an ordered map from key to new value (`None` deletes).
//!
//! Keys are grouped by a short prefix that, for relational keys in key format 2, is the tag and
//! the table or index id (a length byte and that many id bytes). A group whose keys have only
//! ever arrived in ascending order, as the rows of a batch insert usually do, is a sorted
//! vector: an insert compares with the last key and pushes. The first key that arrives out of
//! order turns the group into a map.
//!
//! Walking the groups in prefix order and each group in key order gives every key in byte
//! order, because no group's prefix is a proper prefix of another's: two keys with the same
//! first two bytes get prefixes of the same length, two with different first two bytes get
//! prefixes that differ there, and a key shorter than its prefix length forms a group of its
//! own that holds only itself. Any other key layout is still correct, only grouped less well.

use std::{collections::BTreeMap, ops::Bound};

type Value = Option<Vec<u8>>;

#[derive(Clone, Debug, Default)]
pub(crate) struct WriteSet {
    groups: BTreeMap<Prefix, Group>,
    len: usize,
}

#[derive(Clone, Debug)]
enum Group {
    /// Keys strictly ascending.
    Sorted(Vec<(Vec<u8>, Value)>),
    Map(BTreeMap<Vec<u8>, Value>),
}

/// A group's prefix, held inline so that a new group allocates nothing for it.
#[derive(Clone, Copy, Debug)]
struct Prefix {
    len: u8,
    bytes: [u8; 10],
}

impl Prefix {
    fn new(prefix: &[u8]) -> Self {
        let mut bytes = [0; 10];
        bytes[..prefix.len()].copy_from_slice(prefix);
        Self {
            len: prefix.len() as u8,
            bytes,
        }
    }

    fn as_slice(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }
}

// Ordered and compared as the byte string, so that a map keyed by `Prefix` can be searched
// with a `&[u8]`.
impl PartialEq for Prefix {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Prefix {}

impl PartialOrd for Prefix {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Prefix {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}

impl std::borrow::Borrow<[u8]> for Prefix {
    fn borrow(&self) -> &[u8] {
        self.as_slice()
    }
}

/// The group of `key`: its first byte, and when the second byte is a plausible length of a
/// key format 2 id (at most 8), that many more bytes.
fn prefix(key: &[u8]) -> &[u8] {
    let len = match key.get(1) {
        Some(&id_len) if id_len <= 8 => 2 + usize::from(id_len),
        _ => 2,
    };
    &key[..key.len().min(len)]
}

impl Group {
    fn get(&self, key: &[u8]) -> Option<&Value> {
        match self {
            // A key above the last one, the usual case for an insert, needs one comparison.
            Self::Sorted(entries) => match entries.last() {
                Some((last, _)) if last.as_slice() < key => None,
                _ => entries
                    .binary_search_by(|(other, _)| other.as_slice().cmp(key))
                    .ok()
                    .map(|at| &entries[at].1),
            },
            Self::Map(map) => map.get(key),
        }
    }

    fn make_map(&mut self) -> &mut BTreeMap<Vec<u8>, Value> {
        if let Self::Sorted(entries) = self {
            *self = Self::Map(std::mem::take(entries).into_iter().collect());
        }
        match self {
            Self::Map(map) => map,
            Self::Sorted(_) => unreachable!("converted above"),
        }
    }

    fn insert(&mut self, key: Vec<u8>, value: Value) -> Option<Value> {
        if let Self::Sorted(entries) = self {
            match entries.last() {
                None => {
                    entries.push((key, value));
                    return None;
                }
                Some((last, _)) if last.as_slice() < key.as_slice() => {
                    entries.push((key, value));
                    return None;
                }
                _ => {}
            }
            if let Ok(at) = entries.binary_search_by(|(other, _)| other.cmp(&key)) {
                return Some(std::mem::replace(&mut entries[at].1, value));
            }
        }
        self.make_map().insert(key, value)
    }

    fn remove(&mut self, key: &[u8]) -> Option<Value> {
        if let Self::Sorted(entries) = self {
            // Rolling back a savepoint removes the newest keys first, which are last here.
            if entries
                .last()
                .is_some_and(|(last, _)| last.as_slice() == key)
            {
                return entries.pop().map(|(_, value)| value);
            }
            entries
                .binary_search_by(|(other, _)| other.as_slice().cmp(key))
                .ok()?;
        }
        self.make_map().remove(key)
    }

    fn is_empty(&self) -> bool {
        match self {
            Self::Sorted(entries) => entries.is_empty(),
            Self::Map(map) => map.is_empty(),
        }
    }

    fn range<'a>(&'a self, lower: Bound<&'a [u8]>, upper: Bound<&'a [u8]>) -> GroupRange<'a> {
        match self {
            Self::Sorted(entries) => {
                let start = match lower {
                    Bound::Included(key) => entries.partition_point(|(k, _)| k.as_slice() < key),
                    Bound::Excluded(key) => entries.partition_point(|(k, _)| k.as_slice() <= key),
                    Bound::Unbounded => 0,
                };
                let end = match upper {
                    Bound::Included(key) => entries.partition_point(|(k, _)| k.as_slice() <= key),
                    Bound::Excluded(key) => entries.partition_point(|(k, _)| k.as_slice() < key),
                    Bound::Unbounded => entries.len(),
                };
                GroupRange::Sorted(entries[start..end.max(start)].iter())
            }
            Self::Map(map) => GroupRange::Map(map.range::<[u8], _>((lower, upper))),
        }
    }

    fn iter(&self) -> GroupRange<'_> {
        match self {
            Self::Sorted(entries) => GroupRange::Sorted(entries.iter()),
            Self::Map(map) => GroupRange::Map(map.range::<[u8], _>(..)),
        }
    }
}

/// One group's entries in a range, in key order.
enum GroupRange<'a> {
    Sorted(std::slice::Iter<'a, (Vec<u8>, Value)>),
    Map(std::collections::btree_map::Range<'a, Vec<u8>, Value>),
}

impl<'a> Iterator for GroupRange<'a> {
    type Item = (&'a Vec<u8>, &'a Value);

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Sorted(entries) => entries.next().map(|(key, value)| (key, value)),
            Self::Map(map) => map.next(),
        }
    }
}

impl WriteSet {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn len(&self) -> usize {
        self.len
    }

    pub(crate) fn get(&self, key: &[u8]) -> Option<&Value> {
        self.groups.get(prefix(key))?.get(key)
    }

    pub(crate) fn contains_key(&self, key: &[u8]) -> bool {
        self.get(key).is_some()
    }

    /// Sets `key`, returning the value it replaced, like `BTreeMap::insert`.
    pub(crate) fn insert(&mut self, key: Vec<u8>, value: Value) -> Option<Value> {
        let prior = match self.groups.get_mut(prefix(&key)) {
            Some(group) => group.insert(key, value),
            None => {
                let group = Prefix::new(prefix(&key));
                self.groups.insert(group, Group::Sorted(vec![(key, value)]));
                None
            }
        };
        if prior.is_none() {
            self.len += 1;
        }
        prior
    }

    /// Removes `key`, returning its value, like `BTreeMap::remove`.
    pub(crate) fn remove(&mut self, key: &[u8]) -> Option<Value> {
        let group = self.groups.get_mut(prefix(key))?;
        let removed = group.remove(key)?;
        if group.is_empty() {
            self.groups.remove(prefix(key));
        }
        self.len -= 1;
        Some(removed)
    }

    /// The entries with keys in the range, in key order.
    pub(crate) fn range<'a>(
        &'a self,
        lower: Bound<&'a [u8]>,
        upper: Bound<&'a [u8]>,
    ) -> impl Iterator<Item = (&'a Vec<u8>, &'a Value)> + 'a {
        // A group before the lower key's own holds only smaller keys; see the module notes.
        let first = match lower {
            Bound::Included(key) | Bound::Excluded(key) => Bound::Included(prefix(key)),
            Bound::Unbounded => Bound::Unbounded,
        };
        self.groups
            .range::<[u8], _>((first, Bound::Unbounded))
            // A group whose prefix is above the upper key holds only larger keys.
            .take_while(move |(group, _)| match upper {
                Bound::Included(key) | Bound::Excluded(key) => group.as_slice() <= key,
                Bound::Unbounded => true,
            })
            .flat_map(move |(_, group)| group.range(lower, upper))
    }

    /// Every entry, in key order.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (&Vec<u8>, &Value)> {
        self.groups.values().flat_map(Group::iter)
    }

    pub(crate) fn keys(&self) -> impl Iterator<Item = &Vec<u8>> {
        self.iter().map(|(key, _)| key)
    }
}

impl PartialEq for WriteSet {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl Eq for WriteSet {}

#[cfg(test)]
mod tests {
    use super::*;

    /// Applies the same operations to a `WriteSet` and a `BTreeMap` and compares every view.
    fn check(operations: &[(Vec<u8>, Option<Value>)]) {
        let mut set = WriteSet::new();
        let mut model: BTreeMap<Vec<u8>, Value> = BTreeMap::new();
        for (key, operation) in operations {
            match operation {
                Some(value) => {
                    assert_eq!(
                        set.insert(key.clone(), value.clone()),
                        model.insert(key.clone(), value.clone())
                    );
                }
                None => assert_eq!(set.remove(key), model.remove(key)),
            }
            assert_eq!(set.len(), model.len());
        }
        assert!(set.iter().eq(model.iter()));
        let mut probes: Vec<Vec<u8>> = model.keys().cloned().collect();
        probes.extend(operations.iter().map(|(key, _)| key.clone()));
        probes.extend([
            vec![],
            vec![0],
            vec![0xff; 12],
            vec![1; 9],
            vec![1; 8],
            vec![0x20, 1],
            vec![0x20, 2, 1],
        ]);
        for probe in &probes {
            assert_eq!(set.get(probe), model.get(probe), "get {probe:?}");
        }
        for lower in &probes {
            for upper in &probes {
                for (lower, upper) in [
                    (
                        Bound::Included(lower.as_slice()),
                        Bound::Excluded(upper.as_slice()),
                    ),
                    (
                        Bound::Excluded(lower.as_slice()),
                        Bound::Included(upper.as_slice()),
                    ),
                    (Bound::Included(lower.as_slice()), Bound::Unbounded),
                    (Bound::Unbounded, Bound::Excluded(upper.as_slice())),
                ] {
                    if let (
                        Bound::Included(l) | Bound::Excluded(l),
                        Bound::Included(u) | Bound::Excluded(u),
                    ) = (lower, upper)
                        && (l > u
                            || (l == u
                                && !matches!(
                                    (lower, upper),
                                    (Bound::Included(_), Bound::Included(_))
                                )))
                    {
                        // BTreeMap panics on a range that starts after it ends.
                        continue;
                    }
                    assert!(
                        set.range(lower, upper)
                            .eq(model.range::<[u8], _>((lower, upper))),
                        "range {lower:?} {upper:?}"
                    );
                }
            }
        }
    }

    /// A key-format-2 style key: tag, a one-byte id length and the id, then `rest`.
    fn long_key(prefix: u8, rest: &[u8]) -> Vec<u8> {
        let mut key = vec![0x20, 1, prefix];
        key.extend_from_slice(rest);
        key
    }

    #[test]
    fn matches_an_ordered_map() {
        let put = |key: Vec<u8>, value: u8| (key, Some(Some(vec![value])));
        let del = |key: Vec<u8>| (key, None);
        check(&[
            // Ascending rows of one table, then of another, interleaved with index entries.
            put(long_key(1, &[1]), 1),
            put(long_key(2, &[9]), 2),
            put(long_key(1, &[2]), 3),
            put(long_key(2, &[3]), 4),
            put(long_key(1, &[3]), 5),
            // A replaced and a deleted value in a sorted group.
            put(long_key(1, &[2]), 6),
            (long_key(1, &[4]), Some(None)),
            // The newest key removed, then one in the middle.
            del(long_key(1, &[4])),
            del(long_key(1, &[1])),
            del(long_key(9, &[1])),
            // Short keys, a key equal to a prefix, and the empty key.
            put(vec![1], 7),
            put(vec![1, 1], 8),
            put(vec![1; 9], 9),
            // Ids of different lengths, a key cut short inside its id, and a second byte above 8.
            put(vec![0x20, 2, 1, 0, 5], 13),
            put(vec![0x20, 2, 1], 14),
            put(vec![0x20, 1], 15),
            put(vec![0x20, 9, 1, 2], 16),
            put(vec![0x20, 0, 7], 17),
            put(vec![1; 8], 10),
            put(vec![], 11),
            put(long_key(1, &[]), 12),
            del(vec![1, 1]),
            del(long_key(2, &[9])),
            del(long_key(2, &[3])),
        ]);
    }

    #[test]
    fn matches_an_ordered_map_on_random_operations() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..40 {
            let mut operations = Vec::new();
            for _ in 0..60 {
                let draw = next();
                let len = (draw % 12) as usize;
                let mut key: Vec<u8> = (0..len)
                    .map(|i| ((draw >> (8 + i * 3)) % 3) as u8)
                    .collect();
                // Mostly ascending runs, as batch inserts write them.
                if draw % 4 != 0 {
                    key = long_key(1, &(operations.len() as u32).to_be_bytes());
                }
                let operation = match draw % 7 {
                    0 => None,
                    1 => Some(None),
                    _ => Some(Some(vec![(draw >> 40) as u8])),
                };
                operations.push((key, operation));
            }
            check(&operations);
        }
    }
}
