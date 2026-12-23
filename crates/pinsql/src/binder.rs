// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The binder: resolves names against a catalog, gives every expression a static type, infers
//! parameter types and converts literals to their target types. It implements
//! `docs/SQL_SEMANTICS.md`. It reads the catalog only and never executes anything.

mod aggregate;
mod catalog;
mod expr;
mod statements;
mod types;

#[cfg(test)]
mod tests;

use pincore::relational::DataType;

pub use catalog::{Catalog, MemoryCatalog};
pub use types::{
    AggregateFunction, BoundAggregate, BoundAggregation, BoundAssignment, BoundColumn,
    BoundCreateIndex, BoundCreateTable, BoundDelete, BoundDropIndex, BoundDropTable, BoundExpr,
    BoundExprKind, BoundIndex, BoundInsert, BoundJoin, BoundOrder, BoundProjection, BoundSelect,
    BoundStatement, BoundStatementKind, BoundTableRef, BoundUpdate, ObjectId, ParameterSlot,
    SchemaStamp, SqlType,
};

use crate::ast::{Ident, ParsedStatement};
use crate::{Error, ErrorKind, Result, Span};

/// The schema of an unqualified table name.
pub const DEFAULT_SCHEMA: &str = "public";

/// Binds a parsed statement against a catalog.
///
/// The returned statement records a [`SchemaStamp`] for every table it depends on. Errors carry
/// the span of the offending name or expression.
pub fn bind(parsed: &ParsedStatement, catalog: &mut dyn Catalog) -> Result<BoundStatement> {
    let mut binder = Binder {
        catalog,
        params: vec![None; parsed.parameter_count as usize],
        dependencies: Vec::new(),
        aggregates: None,
    };
    let kind = binder.statement(&parsed.statement)?;
    let parameters = binder.parameter_slots(parsed.statement.span())?;
    Ok(BoundStatement {
        kind,
        parameters,
        dependencies: binder.dependencies,
    })
}

/// Per-statement binding state.
pub(crate) struct Binder<'c> {
    catalog: &'c mut dyn Catalog,
    /// One slot per parameter index. A slot is filled the first time a typed position fixes it.
    params: Vec<Option<ParamUse>>,
    dependencies: Vec<SchemaStamp>,
    /// The aggregates found so far while binding a select list, `HAVING` or `ORDER BY`. `None`
    /// where aggregates are not allowed: `WHERE`, `GROUP BY`, DML, DDL and inside an aggregate's
    /// own argument.
    aggregates: Option<Vec<BoundAggregate>>,
}

#[derive(Clone, Copy, Debug)]
struct ParamUse {
    data_type: DataType,
}

impl Binder<'_> {
    fn parameter_slots(&self, span: Span) -> Result<Vec<ParameterSlot>> {
        self.params
            .iter()
            .enumerate()
            .map(|(index, slot)| match slot {
                Some(used) => Ok(ParameterSlot {
                    index: index as u32,
                    data_type: used.data_type,
                }),
                None => Err(Error::at(
                    ErrorKind::Semantic,
                    span,
                    format!(
                        "cannot infer the type of parameter {}; use it in a typed position",
                        index + 1
                    ),
                )),
            })
            .collect()
    }
}

/// Whether `name` satisfies the catalog rule: 1 to 63 bytes of ASCII lowercase letters, digits
/// and `_`, starting with a letter or `_`, and not starting with `pin_`.
pub(crate) fn check_name(ident: &Ident) -> Result<()> {
    let bytes = ident.name.as_bytes();
    let valid = (1..=63).contains(&bytes.len())
        && (bytes[0].is_ascii_lowercase() || bytes[0] == b'_')
        && bytes
            .iter()
            .all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && !ident.name.starts_with("pin_");
    if valid {
        Ok(())
    } else {
        Err(Error::at(
            ErrorKind::Semantic,
            ident.span,
            format!(
                "invalid or reserved identifier `{}`: names are 1-63 lowercase ASCII letters, digits or `_`, start with a letter or `_`, and do not start with `pin_`",
                ident.name
            ),
        ))
    }
}
