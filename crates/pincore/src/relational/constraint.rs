// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Table constraints declared at creation: UNIQUE, CHECK and FOREIGN KEY.
//!
//! * A UNIQUE constraint is a unique secondary index flagged as a constraint, so it reuses
//!   unique-index enforcement and cannot be dropped with `drop_index`.
//! * A CHECK constraint is a [`CheckExpr`] evaluated against every row a writer stages.
//! * A FOREIGN KEY references the parent table's full primary key. The child gets a
//!   constraint index on the referencing columns, which the parent side uses to find
//!   referencing rows. Both sides are checked immediately and protected against
//!   snapshot-isolation write skew; see `docs/FOREIGN_KEYS.md`.

use super::check::{Check, CheckExpr};
use super::index::IndexId;
use super::key::TableId;

/// What happens to referencing rows when a referenced row is deleted or its key changes.
///
/// Both supported actions reject the change while a referencing row exists. Constraints are
/// checked at the end of each operation (not deferred), so `NoAction` and `Restrict` behave
/// the same. Cascading and SET NULL / SET DEFAULT actions are not supported.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[repr(u8)]
pub enum ReferentialAction {
    #[default]
    NoAction = 1,
    Restrict = 2,
}

impl ReferentialAction {
    pub(crate) fn from_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(Self::NoAction),
            2 => Some(Self::Restrict),
            _ => None,
        }
    }
}

/// A foreign key to be created with a table.
#[derive(Clone, Debug, PartialEq)]
pub struct ForeignKeyDefinition {
    pub name: String,
    /// Referencing columns of the new table, matched positionally to the parent's primary key.
    pub columns: Vec<usize>,
    pub parent_schema: String,
    /// The parent table. Naming the new table itself declares a self-reference.
    pub parent_table: String,
    pub on_delete: ReferentialAction,
    pub on_update: ReferentialAction,
}

/// Constraints declared together with a table. Every name must be a valid identifier, and
/// names are unique among the table's constraints. UNIQUE and FOREIGN KEY names also name
/// their indexes, so they must not collide with another index in the schema.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableConstraints {
    pub(crate) unique: Vec<(String, Vec<usize>)>,
    pub(crate) checks: Vec<Check>,
    pub(crate) foreign_keys: Vec<ForeignKeyDefinition>,
}

impl TableConstraints {
    pub fn new() -> Self {
        Self::default()
    }

    /// A UNIQUE constraint over `columns`, in order.
    pub fn unique(mut self, name: impl Into<String>, columns: Vec<usize>) -> Self {
        self.unique.push((name.into(), columns));
        self
    }

    pub fn check(mut self, name: impl Into<String>, expr: CheckExpr) -> Self {
        self.checks.push(Check {
            name: name.into(),
            expr,
        });
        self
    }

    pub fn foreign_key(mut self, definition: ForeignKeyDefinition) -> Self {
        self.foreign_keys.push(definition);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.unique.is_empty() && self.checks.is_empty() && self.foreign_keys.is_empty()
    }
}

/// A stored foreign key of a child table.
#[derive(Clone, Debug, PartialEq)]
pub struct ForeignKey {
    pub(crate) name: String,
    pub(crate) columns: Vec<usize>,
    pub(crate) parent: TableId,
    /// The child's constraint index over `columns`.
    pub(crate) index: IndexId,
    pub(crate) on_delete: ReferentialAction,
    pub(crate) on_update: ReferentialAction,
}

impl ForeignKey {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn columns(&self) -> &[usize] {
        &self.columns
    }
    pub fn parent(&self) -> TableId {
        self.parent
    }
    pub fn index(&self) -> IndexId {
        self.index
    }
    pub fn on_delete(&self) -> ReferentialAction {
        self.on_delete
    }
    pub fn on_update(&self) -> ReferentialAction {
        self.on_update
    }
}

/// A foreign key of another table (or of this one) that references this table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub(crate) child: TableId,
    pub(crate) name: String,
}

impl Reference {
    pub fn child(&self) -> TableId {
        self.child
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}
