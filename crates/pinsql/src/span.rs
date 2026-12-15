// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

/// A half-open byte range `start..end` into the SQL source text.
///
/// Spans produced by PinSQL always satisfy `start <= end <= source.len()` and lie on UTF-8
/// character boundaries.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub const fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    /// The smallest span covering both `self` and `other`.
    pub fn to(self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    pub fn len(self) -> usize {
        (self.end - self.start) as usize
    }

    pub fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// The source text this span covers, or `None` if it is out of range or not on character
    /// boundaries for `source`.
    pub fn slice(self, source: &str) -> Option<&str> {
        source.get(self.start as usize..self.end as usize)
    }
}
