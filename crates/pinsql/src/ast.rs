// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The syntax tree produced by the parser.
//!
//! Nodes own their text (identifiers are already case-folded or unescaped), so an AST outlives
//! the SQL source and can be stored in a prepared statement. Every node that can be the subject
//! of a diagnostic carries a [`Span`] into the original source. Enums are `#[non_exhaustive]`
//! so later phases can add statements and expressions without breaking matchers outside the
//! crate.

use crate::Span;

/// A name after lexical processing: unquoted names are ASCII-lowercased, quoted names are
/// unescaped and kept exactly.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Ident {
    pub name: String,
    pub span: Span,
}

/// `[schema '.'] table`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TableName {
    pub schema: Option<Ident>,
    pub name: Ident,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Statement {
    CreateTable(CreateTable),
    DropTable(DropTable),
    CreateIndex(CreateIndex),
    DropIndex(DropIndex),
    Insert(Insert),
    /// Boxed: with its clauses a SELECT is much larger than every other statement.
    Select(Box<Select>),
    Update(Update),
    Delete(Delete),
    Begin {
        span: Span,
    },
    Commit {
        span: Span,
    },
    /// `ROLLBACK`, or `ROLLBACK TO [SAVEPOINT] name` when `savepoint` is set.
    Rollback {
        savepoint: Option<Ident>,
        span: Span,
    },
    Savepoint {
        name: Ident,
        span: Span,
    },
    Release {
        name: Ident,
        span: Span,
    },
    /// `ANALYZE [table]`: gathers planner statistics for one table, or for every table.
    Analyze {
        table: Option<TableName>,
        span: Span,
    },
    /// `EXPLAIN [COSTS | ANALYZE]` before a `SELECT`, `INSERT`, `UPDATE` or `DELETE`
    /// (`ANALYZE`: `SELECT` only).
    Explain {
        statement: Box<Statement>,
        mode: ExplainMode,
        span: Span,
    },
}

/// What an `EXPLAIN` shows.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExplainMode {
    /// `EXPLAIN`: the plan.
    Plan,
    /// `EXPLAIN COSTS`: the plan with estimated rows and cost per operator, and the plans the
    /// planner compared and did not choose.
    Costs,
    /// `EXPLAIN ANALYZE`: runs the statement and shows estimated and actual rows, time and
    /// memory per operator.
    Analyze,
}

impl Statement {
    pub fn span(&self) -> Span {
        match self {
            Self::CreateTable(s) => s.span,
            Self::DropTable(s) => s.span,
            Self::CreateIndex(s) => s.span,
            Self::DropIndex(s) => s.span,
            Self::Insert(s) => s.span,
            Self::Select(s) => s.span,
            Self::Update(s) => s.span,
            Self::Delete(s) => s.span,
            Self::Begin { span }
            | Self::Commit { span }
            | Self::Rollback { span, .. }
            | Self::Savepoint { span, .. }
            | Self::Release { span, .. }
            | Self::Analyze { span, .. }
            | Self::Explain { span, .. } => *span,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum TypeName {
    Boolean,
    TinyInt,
    SmallInt,
    Integer,
    BigInt,
    UBigInt,
    Real,
    Double,
    Text,
    Blob,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ColumnDef {
    pub name: Ident,
    pub type_name: TypeName,
    pub type_span: Span,
    /// `Some(true)` for `NOT NULL`, `Some(false)` for `NULL`, `None` if unspecified.
    pub not_null: Option<bool>,
    /// Column-level `PRIMARY KEY`.
    pub primary_key: bool,
    /// `DEFAULT` constant; the parser only accepts `[+|-] literal`.
    pub default: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CreateTable {
    pub if_not_exists: bool,
    pub table: TableName,
    pub columns: Vec<ColumnDef>,
    /// Table-level `PRIMARY KEY (...)`, if present.
    pub primary_key: Option<Vec<Ident>>,
    /// UNIQUE, CHECK and FOREIGN KEY constraints in source order. A column-level constraint
    /// appears here with that column as its column list.
    pub constraints: Vec<TableConstraint>,
    pub span: Span,
}

/// `[CONSTRAINT name] UNIQUE (...) | CHECK (expr) | FOREIGN KEY (...) REFERENCES ...`.
#[derive(Clone, Debug, PartialEq)]
pub struct TableConstraint {
    pub name: Option<Ident>,
    pub kind: ConstraintKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ConstraintKind {
    Unique(Vec<Ident>),
    Check(Expr),
    ForeignKey(ForeignKeyClause),
}

/// `FOREIGN KEY (columns) REFERENCES parent [(parent_columns)] [ON DELETE a] [ON UPDATE a]`.
#[derive(Clone, Debug, PartialEq)]
pub struct ForeignKeyClause {
    pub columns: Vec<Ident>,
    pub parent: TableName,
    /// `None` references the parent's primary key.
    pub parent_columns: Option<Vec<Ident>>,
    pub on_delete: ReferentialAction,
    pub on_update: ReferentialAction,
}

/// Supported referential actions. Constraints are checked immediately, so both reject a
/// change that would leave a referencing row without its referenced row.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ReferentialAction {
    #[default]
    NoAction,
    Restrict,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DropTable {
    pub if_exists: bool,
    pub table: TableName,
    pub span: Span,
}

/// `CREATE [UNIQUE] INDEX [IF NOT EXISTS] name ON [schema.]table (column [ASC], ...)`.
///
/// The index lives in the table's schema. `DESC` columns are rejected by the parser.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateIndex {
    pub unique: bool,
    pub if_not_exists: bool,
    pub name: Ident,
    pub table: TableName,
    pub columns: Vec<Ident>,
    pub span: Span,
}

/// `DROP INDEX [IF EXISTS] [schema.]name`.
#[derive(Clone, Debug, PartialEq)]
pub struct DropIndex {
    pub if_exists: bool,
    /// The index name, qualified by its schema when one is given.
    pub name: TableName,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Insert {
    pub table: TableName,
    /// Explicit column list; `None` means all columns in table order.
    pub columns: Option<Vec<Ident>>,
    pub rows: Vec<Vec<Expr>>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum SelectItem {
    /// `*`
    Wildcard {
        span: Span,
    },
    Expr {
        expr: Expr,
        alias: Option<Ident>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Select {
    /// `SELECT DISTINCT`. `SELECT ALL` is the default and leaves this false.
    pub distinct: bool,
    pub items: Vec<SelectItem>,
    pub from: TableName,
    /// `FROM t [AS] alias`.
    pub from_alias: Option<Ident>,
    /// `JOIN` clauses after the first table, in source order.
    pub joins: Vec<Join>,
    pub filter: Option<Expr>,
    /// `GROUP BY` expressions; empty when there is no `GROUP BY`.
    pub group_by: Vec<Expr>,
    pub having: Option<Expr>,
    /// `ORDER BY` items in source order; empty when there is no `ORDER BY`.
    pub order_by: Vec<OrderItem>,
    pub limit: Option<Expr>,
    pub offset: Option<Expr>,
    pub span: Span,
}

/// `[INNER | LEFT [OUTER] | CROSS] JOIN table [[AS] alias] [ON expr]`.
#[derive(Clone, Debug, PartialEq)]
pub struct Join {
    pub kind: JoinKind,
    pub table: TableName,
    pub alias: Option<Ident>,
    /// The join condition. `None` only for `CROSS JOIN`.
    pub on: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum JoinKind {
    /// `JOIN`, `INNER JOIN` and `CROSS JOIN`: rows of both sides whose combination satisfies the
    /// condition.
    Inner,
    /// `LEFT [OUTER] JOIN`: every left row, combined with each right row that satisfies the
    /// condition, or with NULLs when none does.
    Left,
}

/// One `ORDER BY` item: `expr [ASC | DESC] [NULLS FIRST | NULLS LAST]`.
///
/// `expr` may be an output column's alias or a 1-based output column number; the binder
/// resolves both.
#[derive(Clone, Debug, PartialEq)]
pub struct OrderItem {
    pub expr: Expr,
    pub descending: bool,
    /// `Some(true)` for `NULLS FIRST`, `Some(false)` for `NULLS LAST`, `None` if unspecified:
    /// NULL then sorts before every value in ascending order and after every value in descending
    /// order, as in SQLite.
    pub nulls_first: Option<bool>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Assignment {
    pub column: Ident,
    pub value: Expr,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub table: TableName,
    pub assignments: Vec<Assignment>,
    pub filter: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Delete {
    pub table: TableName,
    pub filter: Option<Expr>,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Literal {
    /// Unsigned magnitude; a leading `-` is a separate unary operator.
    Integer(u64),
    /// Decimal or exponent literal, kept as written so the binder can choose f32 or f64.
    Decimal(String),
    String(String),
    Blob(Vec<u8>),
    Boolean(bool),
    Null,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum UnaryOp {
    Not,
    Neg,
    Plus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum BinaryOp {
    Or,
    And,
    Eq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Concat,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum ExprKind {
    Literal(Literal),
    /// Zero-based parameter index. `?` placeholders are numbered left to right; `$N` is `N - 1`.
    Parameter(u32),
    /// `[table '.'] column`.
    Column {
        table: Option<Ident>,
        column: Ident,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },
    Binary {
        op: BinaryOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// `operand IS [NOT] NULL`.
    IsNull {
        operand: Box<Expr>,
        negated: bool,
    },
    /// A parenthesized expression, kept so diagnostics can point at the parentheses.
    Nested(Box<Expr>),
    /// `name(args)`, `name(*)` or `name(DISTINCT arg)`. The binder decides which names exist;
    /// today only the aggregates `COUNT`, `SUM`, `AVG`, `MIN` and `MAX`.
    Function {
        name: Ident,
        args: Vec<Expr>,
        /// `name(*)`; `args` is then empty.
        star: bool,
        distinct: bool,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }
}

/// A parsed statement plus its parameter count.
#[derive(Clone, Debug, PartialEq)]
pub struct ParsedStatement {
    pub statement: Statement,
    /// Number of parameters: the count of `?` placeholders, or the largest `$N`.
    pub parameter_count: u32,
}
