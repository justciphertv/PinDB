// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Output of the binder: resolved tables, typed expressions and bound statements.

use std::{cell::RefCell, ptr, sync::Arc};

use pincore::relational::{
    Column, DataType, IndexDefinition, Table, TableConstraints, TableDefinition, TableId,
    TableStatistics, Value, ValueRef,
};

use crate::Span;
use crate::ast::{BinaryOp, JoinKind};

/// A catalog object identifier.
///
/// Storage-backed catalogs use the `pincore` [`TableId`]. The in-memory catalog assigns its own,
/// because `pincore` does not let other crates construct a `TableId`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ObjectId(u64);

impl ObjectId {
    pub fn get(self) -> u64 {
        self.0
    }

    pub(crate) fn new(id: u64) -> Self {
        Self(id)
    }
}

impl From<TableId> for ObjectId {
    fn from(id: TableId) -> Self {
        Self(id.get())
    }
}

/// Identifies one table version a bound statement depends on.
///
/// A stamp changes when the table is renamed, gains a column, or is dropped and recreated (which
/// allocates a new `table_id`). Prepared statements compare stamps to decide whether to rebind.
/// The fingerprint is an exact canonical encoding of the table name, every column (name, type,
/// nullability, default) and the primary-key positions, so equal stamps mean equal definitions.
///
/// The index section is a separate canonical encoding of the table's ready secondary indexes
/// (id, uniqueness, columns, in id order). Index ids are never reused, so creating, dropping,
/// finishing or dropping and recreating an index under the same name always changes it. A
/// statement whose plan cannot depend on indexes (`INSERT`) carries a stamp without the
/// section ([`SchemaStamp::ignoring_indexes`]), so index DDL does not invalidate it.
#[derive(Clone, Debug)]
pub struct SchemaStamp {
    table_id: ObjectId,
    fingerprint: Arc<[u8]>,
    indexes: Option<Arc<[u8]>>,
    descriptor: Option<Arc<Table>>,
}

impl PartialEq for SchemaStamp {
    fn eq(&self, other: &Self) -> bool {
        self.table_id == other.table_id
            && self.fingerprint == other.fingerprint
            && self.indexes == other.indexes
    }
}

impl Eq for SchemaStamp {}

impl SchemaStamp {
    pub fn table_id(&self) -> ObjectId {
        self.table_id
    }

    pub fn fingerprint(&self) -> &[u8] {
        &self.fingerprint
    }

    /// The canonical encoding of the ready indexes, or `None` for a stamp that ignores them.
    pub fn index_fingerprint(&self) -> Option<&[u8]> {
        self.indexes.as_deref()
    }

    /// This stamp without its index section: it accepts any set of indexes.
    #[must_use]
    pub fn ignoring_indexes(mut self) -> Self {
        self.indexes = None;
        self
    }

    /// Whether a guard holding this stamp accepts a table whose current stamp is `actual`.
    /// The index section is compared only when this stamp has one.
    pub(crate) fn accepts(&self, actual: &SchemaStamp) -> bool {
        self.table_id == actual.table_id
            && self.fingerprint == actual.fingerprint
            && (self.indexes.is_none() || self.indexes == actual.indexes)
    }

    pub(crate) fn shares_descriptor(&self, table: &Table) -> bool {
        self.descriptor
            .as_deref()
            .is_some_and(|known| ptr::eq(known, table))
    }

    pub(crate) fn matches_definition(&self, table: &Table) -> bool {
        if self.shares_descriptor(table) {
            return true;
        }
        let id = table.id().into();
        if self.table_id != id {
            return false;
        }
        let definition = table.layout().definition();
        let columns: Vec<_> = definition
            .columns()
            .iter()
            .map(BoundColumn::from_column)
            .collect();
        let actual = Self::new(id, table.name(), &columns, definition.primary_key())
            .with_indexes(&ready_indexes(table));
        self.accepts(&actual)
    }

    fn with_indexes(mut self, indexes: &[BoundIndex]) -> Self {
        let mut ordered: Vec<&BoundIndex> = indexes.iter().collect();
        ordered.sort_by_key(|index| index.id);
        let mut out = Vec::new();
        put_len(&mut out, ordered.len());
        for index in ordered {
            out.extend(index.id.get().to_le_bytes());
            out.push(u8::from(index.unique));
            put_len(&mut out, index.columns.len());
            for &position in index.columns.iter() {
                put_len(&mut out, position);
            }
        }
        self.indexes = Some(out.into());
        self
    }

    pub(crate) fn new(
        table_id: ObjectId,
        name: &str,
        columns: &[BoundColumn],
        primary_key: &[usize],
    ) -> Self {
        let mut out = Vec::new();
        put_bytes(&mut out, name.as_bytes());
        put_len(&mut out, columns.len());
        for column in columns {
            put_bytes(&mut out, column.name.as_bytes());
            out.push(column.data_type as u8);
            out.push(u8::from(column.nullable));
            match &column.default {
                None => out.push(0),
                Some(value) => {
                    out.push(1);
                    put_value(&mut out, value);
                }
            }
        }
        put_len(&mut out, primary_key.len());
        for &position in primary_key {
            put_len(&mut out, position);
        }
        Self {
            table_id,
            fingerprint: out.into(),
            indexes: None,
            descriptor: None,
        }
        .with_indexes(&[])
    }
}

/// The ready secondary indexes of a storage descriptor, in descriptor order. Indexes still being
/// built are left out: queries never use them, and finishing one changes the stamp.
fn ready_indexes(table: &Table) -> Vec<BoundIndex> {
    table
        .indexes()
        .iter()
        .filter(|index| index.is_ready())
        .map(|index| BoundIndex {
            id: ObjectId::new(index.id().get()),
            name: index.name().to_owned(),
            columns: index.columns().into(),
            unique: index.is_unique(),
        })
        .collect()
}

fn put_len(out: &mut Vec<u8>, len: usize) {
    // Tables have at most 32 columns and names at most 63 bytes, so this never truncates.
    out.extend(u32::try_from(len).unwrap_or(u32::MAX).to_le_bytes());
}

fn put_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    put_len(out, bytes.len());
    out.extend_from_slice(bytes);
}

fn put_value(out: &mut Vec<u8>, value: &Value) {
    match value {
        Value::Null => out.push(0),
        Value::Boolean(v) => out.extend([1, u8::from(*v)]),
        Value::Int8(v) => {
            out.push(2);
            out.extend(v.to_le_bytes());
        }
        Value::Int16(v) => {
            out.push(3);
            out.extend(v.to_le_bytes());
        }
        Value::Int32(v) => {
            out.push(4);
            out.extend(v.to_le_bytes());
        }
        Value::Int64(v) => {
            out.push(5);
            out.extend(v.to_le_bytes());
        }
        Value::UInt64(v) => {
            out.push(6);
            out.extend(v.to_le_bytes());
        }
        Value::Float32(v) => {
            out.push(7);
            out.extend(v.to_bits().to_le_bytes());
        }
        Value::Float64(v) => {
            out.push(8);
            out.extend(v.to_bits().to_le_bytes());
        }
        Value::Text(v) => {
            out.push(9);
            put_bytes(out, v.as_bytes());
        }
        Value::Blob(v) => {
            out.push(10);
            put_bytes(out, v);
        }
    }
}

/// A column of a resolved table. Its position is its index in [`BoundTableRef::columns`].
#[derive(Clone, Debug, PartialEq)]
pub struct BoundColumn {
    pub name: String,
    pub data_type: DataType,
    pub nullable: bool,
    pub default: Option<Value>,
}

impl BoundColumn {
    fn from_column(column: &Column) -> Self {
        Self {
            name: column.name().to_owned(),
            data_type: column.data_type(),
            nullable: column.is_nullable(),
            default: column.default_value().map(ValueRef::to_owned),
        }
    }
}

/// A ready secondary index of a bound table, as the planner sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoundIndex {
    /// The storage index id. Stable for the life of the index and never reused.
    pub id: ObjectId,
    pub name: String,
    /// Table column positions, in index order.
    pub columns: Arc<[usize]>,
    pub unique: bool,
}

/// Bound tables remembered per thread by [`BoundTableRef::from_descriptor`].
const BOUND_MEMO: usize = 8;

/// A table resolved in a catalog snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundTableRef {
    /// Shared so that the copies a statement keeps (its plan, its guards, the per-thread memo of
    /// bound tables) do not each allocate the names again.
    pub schema: Arc<str>,
    pub name: Arc<str>,
    pub stamp: SchemaStamp,
    /// Shared so that cloning a bound table (once per bind of a cached descriptor) does not copy
    /// the column list.
    pub columns: Arc<[BoundColumn]>,
    pub primary_key: Arc<[usize]>,
    /// Ready secondary indexes, in descriptor order.
    pub indexes: Arc<[BoundIndex]>,
    /// What `ANALYZE` last gathered for this table, if it still describes its columns. The
    /// planner uses it to estimate costs; without it, plans follow the fixed rules.
    pub statistics: Option<Arc<TableStatistics>>,
}

impl BoundTableRef {
    pub fn new(schema: &str, name: &str, id: ObjectId, definition: &TableDefinition) -> Self {
        let columns: Arc<[BoundColumn]> = definition
            .columns()
            .iter()
            .map(BoundColumn::from_column)
            .collect();
        let primary_key: Arc<[usize]> = definition.primary_key().into();
        let stamp = SchemaStamp::new(id, name, &columns, &primary_key);
        Self {
            schema: schema.into(),
            name: name.into(),
            stamp,
            columns,
            primary_key,
            indexes: Arc::from(Vec::new()),
            statistics: None,
        }
    }

    /// This table with `indexes` as its ready secondary indexes. The stamp's index section is
    /// recomputed.
    #[must_use]
    pub fn with_indexes(mut self, indexes: Vec<BoundIndex>) -> Self {
        self.stamp = self.stamp.with_indexes(&indexes);
        self.indexes = indexes.into();
        self
    }

    /// The bound form of a storage descriptor. Descriptors are immutable and shared through the
    /// storage descriptor cache, so the result is memoized per descriptor: each thread keeps the
    /// last [`BOUND_MEMO`] results. An entry holds its descriptor's `Arc`, so the allocation it is
    /// keyed by cannot be freed and reused while the entry exists, and a pointer match means the
    /// same descriptor, whose bound form is always the same.
    pub(crate) fn from_descriptor(schema: &str, table: &Arc<Table>) -> Self {
        thread_local! {
            static MEMO: RefCell<Vec<BoundTableRef>> = const { RefCell::new(Vec::new()) };
        }
        let hit = MEMO.with(|memo| {
            let memo = memo.try_borrow().ok()?;
            memo.iter()
                .find(|bound| *bound.schema == *schema && bound.stamp.shares_descriptor(table))
                .cloned()
        });
        if let Some(bound) = hit {
            return bound;
        }
        let mut bound = Self::new(
            schema,
            table.name(),
            table.id().into(),
            table.layout().definition(),
        )
        .with_indexes(ready_indexes(table));
        bound.stamp.descriptor = Some(Arc::clone(table));
        MEMO.with(|memo| {
            if let Ok(mut memo) = memo.try_borrow_mut() {
                if memo.len() == BOUND_MEMO {
                    memo.remove(0);
                }
                memo.push(bound.clone());
            }
        });
        bound
    }

    pub fn id(&self) -> ObjectId {
        self.stamp.table_id
    }

    pub fn column_position(&self, name: &str) -> Option<usize> {
        self.columns.iter().position(|column| column.name == name)
    }
}

/// The static type of an expression. `Null` is the type of a bare `NULL` before a context gives
/// it one; the binder only leaves it in place where no value type is needed (`NULL IS NULL`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SqlType {
    Null,
    Known(DataType),
}

/// A bound expression. `nullable` is true when the expression may produce NULL.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundExpr {
    pub kind: BoundExprKind,
    pub ty: SqlType,
    pub nullable: bool,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BoundExprKind {
    /// A literal already converted to its target type. `Value::Null` for a typed NULL.
    Literal(Value),
    /// A parameter slot; its type is in the statement's parameter list.
    Parameter(u32),
    /// A column of the statement's table, by position.
    Column(usize),
    Not(Box<BoundExpr>),
    /// Checked numeric negation. Operand is signed or floating point.
    Negate(Box<BoundExpr>),
    /// Binary operator. Operands already share a type, except that integer comparisons may mix
    /// widths (compare by value) and `Widen` nodes are inserted where a narrower type is widened.
    Binary {
        op: BinaryOp,
        left: Box<BoundExpr>,
        right: Box<BoundExpr>,
    },
    IsNull {
        operand: Box<BoundExpr>,
        negated: bool,
    },
    /// Lossless widening: signed integer to a wider signed integer, or `REAL` to `DOUBLE`.
    Widen(Box<BoundExpr>),
    /// The value of aggregate `n` of the statement's [`BoundAggregation`]. Only the binder
    /// produces it, and it rewrites every occurrence to a column of the aggregation's output row
    /// before the statement leaves the binder, so no plan contains one.
    Aggregate(usize),
    /// A column of the outer row of an index nested-loop join, by position in that row. The
    /// planner puts it only in the key expressions and bounds of a join's inner access path,
    /// which are evaluated once per outer row.
    OuterColumn(usize),
}

impl BoundExpr {
    /// Calls `visit` with the position of every column the expression reads.
    pub fn visit_columns(&self, visit: &mut impl FnMut(usize)) {
        match &self.kind {
            BoundExprKind::Literal(_)
            | BoundExprKind::Parameter(_)
            | BoundExprKind::Aggregate(_)
            | BoundExprKind::OuterColumn(_) => {}
            BoundExprKind::Column(position) => visit(*position),
            BoundExprKind::Not(operand)
            | BoundExprKind::Negate(operand)
            | BoundExprKind::Widen(operand)
            | BoundExprKind::IsNull { operand, .. } => operand.visit_columns(visit),
            BoundExprKind::Binary { left, right, .. } => {
                left.visit_columns(visit);
                right.visit_columns(visit);
            }
        }
    }
}

/// The inferred type of one parameter slot.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParameterSlot {
    pub index: u32,
    pub data_type: DataType,
}

/// A statement after binding. Executing it requires no further name or type resolution, provided
/// every stamp in `dependencies` still matches the catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundStatement {
    pub kind: BoundStatementKind,
    /// One slot per parameter, in index order.
    pub parameters: Vec<ParameterSlot>,
    /// The stamps of every table the statement reads, writes or drops.
    pub dependencies: Vec<SchemaStamp>,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum BoundStatementKind {
    CreateTable(Box<BoundCreateTable>),
    DropTable(BoundDropTable),
    CreateIndex(Box<BoundCreateIndex>),
    DropIndex(BoundDropIndex),
    Insert(Box<BoundInsert>),
    Select(Box<BoundSelect>),
    Update(Box<BoundUpdate>),
    Delete(Box<BoundDelete>),
    Begin,
    Commit,
    Rollback {
        savepoint: Option<String>,
    },
    Savepoint {
        name: String,
    },
    Release {
        name: String,
    },
    /// `EXPLAIN` of a bound DML statement.
    Explain {
        inner: Box<BoundStatementKind>,
        mode: crate::ast::ExplainMode,
    },
    /// `ANALYZE`: one resolved table, or every table when `None`.
    Analyze(Option<BoundTableRef>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundCreateTable {
    pub schema: String,
    pub name: String,
    pub if_not_exists: bool,
    /// The table already exists and `IF NOT EXISTS` was given. The executor must do nothing.
    pub already_exists: bool,
    /// Validated with `pincore`'s own rules. Passed to `create_table` when `already_exists` is
    /// false.
    pub definition: TableDefinition,
    /// UNIQUE, CHECK and FOREIGN KEY constraints, with generated names where none was given.
    pub constraints: TableConstraints,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundDropTable {
    pub schema: String,
    pub name: String,
    pub if_exists: bool,
    /// The table exists. If false, `IF EXISTS` was given and the executor must do nothing.
    pub existed: bool,
}

/// `CREATE [UNIQUE] INDEX`. Whether the index already exists is decided at execution, so a
/// prepared statement never acts on a stale answer.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundCreateIndex {
    pub table: BoundTableRef,
    pub name: String,
    pub if_not_exists: bool,
    /// Column positions in the table, in index order.
    pub definition: IndexDefinition,
}

/// `DROP INDEX`. The owning table is found at execution.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundDropIndex {
    pub schema: String,
    pub name: String,
    pub if_exists: bool,
}

/// Each row has one expression per table column, in table order. Omitted columns are already
/// filled with their `DEFAULT` literal or NULL. A NULL that comes from a parameter is checked
/// against `NOT NULL` and primary-key columns at execution.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundInsert {
    pub table: BoundTableRef,
    pub rows: Vec<Vec<BoundExpr>>,
}

/// A bound SELECT. `filter` reads the table row. Without `aggregation`, `projection` and
/// `order_by` read the table row too. With `aggregation`, `projection`, `having` and `order_by`
/// read the aggregation's output row instead. With `distinct`, `order_by` reads the projected
/// row: every key is an output column.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundSelect {
    pub table: BoundTableRef,
    /// The joined tables after `table`, in FROM order. With joins, every expression reads the
    /// combined row: `table`'s columns, then each joined table's, in order.
    pub joins: Vec<BoundJoin>,
    pub projection: Vec<BoundProjection>,
    pub filter: Option<BoundExpr>,
    pub aggregation: Option<BoundAggregation>,
    pub having: Option<BoundExpr>,
    /// `SELECT DISTINCT`: duplicate output rows are dropped, the first one kept.
    pub distinct: bool,
    /// `ORDER BY` keys. An output alias or column number is replaced by the projection's
    /// expression.
    pub order_by: Vec<BoundOrder>,
    /// Typed `UInt64`: a literal or a parameter.
    pub limit: Option<BoundExpr>,
    /// Typed `UInt64`: a literal or a parameter.
    pub offset: Option<BoundExpr>,
}

/// One joined table and its condition, which reads the combined row of the tables up to and
/// including this one.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundJoin {
    pub kind: JoinKind,
    pub table: BoundTableRef,
    /// `None` for `CROSS JOIN`.
    pub on: Option<BoundExpr>,
}

/// The aggregate functions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AggregateFunction {
    /// `COUNT(*)` counts rows; `COUNT(e)` counts rows where `e` is not NULL. BIGINT, never NULL.
    Count,
    /// The sum of the non-NULL values: BIGINT for signed integers, UBIGINT for UBIGINT, DOUBLE
    /// for floats. NULL when there is none. Integer sums are exact and fail with
    /// `NumericOverflow` when the total does not fit.
    Sum,
    /// The mean of the non-NULL numeric values as DOUBLE, or NULL when there is none.
    Avg,
    /// The smallest non-NULL value, in `ORDER BY` order, or NULL. Same type as the argument.
    Min,
    /// The largest non-NULL value, in `ORDER BY` order, or NULL. Same type as the argument.
    Max,
}

/// One aggregate call. Its argument is evaluated against the input row.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundAggregate {
    pub function: AggregateFunction,
    /// `None` for `COUNT(*)`.
    pub arg: Option<BoundExpr>,
    /// `DISTINCT`: each distinct non-NULL argument value counts once.
    pub distinct: bool,
    /// The result type.
    pub ty: DataType,
    pub span: Span,
}

impl BoundAggregate {
    /// Whether the result may be NULL: every aggregate but `COUNT` is NULL over no values.
    pub fn nullable(&self) -> bool {
        self.function != AggregateFunction::Count
    }
}

/// `GROUP BY` and the aggregates of a SELECT. The aggregation's output row is the group-by
/// values, in order, followed by the aggregate values, in order. Without `GROUP BY` the whole
/// input is one group, which exists even when the input is empty.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundAggregation {
    /// Evaluated against the input row.
    pub group_by: Vec<BoundExpr>,
    pub aggregates: Vec<BoundAggregate>,
}

/// One sort key.
#[derive(Clone, Debug, PartialEq)]
pub struct BoundOrder {
    pub expr: BoundExpr,
    pub descending: bool,
    /// Whether NULL sorts before every value. Resolved from `NULLS FIRST`/`NULLS LAST`, or else
    /// true for ascending and false for descending keys, as in SQLite.
    pub nulls_first: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundProjection {
    /// The alias, or the column name for a plain column reference, or empty.
    pub name: String,
    pub expr: BoundExpr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundUpdate {
    pub table: BoundTableRef,
    pub assignments: Vec<BoundAssignment>,
    pub filter: Option<BoundExpr>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundAssignment {
    pub position: usize,
    pub value: BoundExpr,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoundDelete {
    pub table: BoundTableRef,
    pub filter: Option<BoundExpr>,
}
