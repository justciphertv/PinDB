// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! EXPLAIN-style rendering of a [`LogicalPlan`]. The format is stable, because the planner
//! tests compare it directly:
//!
//! * one node per line, children indented two spaces under their parent;
//! * columns print by name, parameters as `$n` (1-based, as written in the SQL), literals in
//!   SQL syntax, and every binary operator in parentheses;
//! * a key tuple prints each value with its key column name: `[tenant: 1, day: $2]`.

use std::fmt::{self, Write};

use pincore::relational::{DataType, Value};

use super::{
    AccessPath, AggregateStrategy, IndexBound, JoinStrategy, KeyBound, LogicalPlan, PlanNode,
    TransactionControl,
};
use crate::ast::BinaryOp;
use crate::ast::JoinKind;
use crate::binder::{
    AggregateFunction, BoundAggregate, BoundExpr, BoundExprKind, BoundIndex, BoundTableRef, SqlType,
};

impl fmt::Display for LogicalPlan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_node(f, &self.root, 0)
    }
}

fn write_node(f: &mut fmt::Formatter<'_>, node: &PlanNode, depth: usize) -> fmt::Result {
    let pad = "  ".repeat(depth);
    let child = depth + 1;
    match node {
        PlanNode::Explain { inner, .. } => {
            writeln!(f, "{pad}Explain")?;
            write_node(f, inner, child)
        }
        PlanNode::CreateTable(create) => {
            let columns: Vec<String> = create
                .definition
                .columns()
                .iter()
                .map(|column| {
                    let mut text = format!(
                        "{} {}{}",
                        column.name(),
                        type_name(column.data_type()),
                        if column.is_nullable() {
                            ""
                        } else {
                            " NOT NULL"
                        }
                    );
                    if let Some(default) = column.default_value() {
                        let _ = write!(text, " DEFAULT {}", value(&default.to_owned()));
                    }
                    text
                })
                .collect();
            let key: Vec<&str> = create
                .definition
                .primary_key()
                .iter()
                .filter_map(|&position| create.definition.columns().get(position))
                .map(|column| column.name())
                .collect();
            writeln!(
                f,
                "{pad}CreateTable {}.{} if_not_exists={} already_exists={} columns=[{}] primary_key=[{}]",
                create.schema,
                create.name,
                create.if_not_exists,
                create.already_exists,
                columns.join(", "),
                key.join(", ")
            )
        }
        PlanNode::DropTable(drop) => writeln!(
            f,
            "{pad}DropTable {}.{} if_exists={} existed={}",
            drop.schema, drop.name, drop.if_exists, drop.existed
        ),
        PlanNode::CreateIndex(create) => writeln!(
            f,
            "{pad}CreateIndex {}.{} on {} unique={} if_not_exists={} columns={:?}",
            create.table.schema,
            create.name,
            create.table.name,
            create.definition.is_unique(),
            create.if_not_exists,
            create.definition.columns()
        ),
        PlanNode::DropIndex(drop) => writeln!(
            f,
            "{pad}DropIndex {}.{} if_exists={}",
            drop.schema, drop.name, drop.if_exists
        ),
        PlanNode::Insert { table, rows } => {
            writeln!(
                f,
                "{pad}Insert {}.{} rows={}",
                table.schema,
                table.name,
                rows.len()
            )?;
            for row in rows {
                let values: Vec<String> = row.iter().map(|expr| expression(expr, None)).collect();
                writeln!(f, "{}row ({})", "  ".repeat(child), values.join(", "))?;
            }
            Ok(())
        }
        PlanNode::Scan { table, access, .. } => {
            writeln!(
                f,
                "{pad}Scan {}.{} {}",
                table.schema,
                table.name,
                access_path(access, table)
            )
        }
        PlanNode::Filter { input, predicates } => {
            let names = names_of(input);
            let text: Vec<String> = predicates
                .iter()
                .map(|predicate| expression(predicate, names.as_deref()))
                .collect();
            writeln!(f, "{pad}Filter {}", text.join(" AND "))?;
            write_node(f, input, child)
        }
        PlanNode::Project { input, columns } => {
            let names = names_of(input);
            let items: Vec<String> = columns
                .iter()
                .map(|column| {
                    let rendered = expression(&column.expr, names.as_deref());
                    if column.name.is_empty() || column.name == rendered {
                        rendered
                    } else {
                        format!("{rendered} AS {}", column.name)
                    }
                })
                .collect();
            writeln!(f, "{pad}Project [{}]", items.join(", "))?;
            write_node(f, input, child)
        }
        PlanNode::Sort { input, keys, top } => {
            let names = names_of(input);
            let items: Vec<String> = keys
                .iter()
                .map(|key| {
                    let mut text = expression(&key.expr, names.as_deref());
                    text.push_str(if key.descending { " DESC" } else { " ASC" });
                    if key.nulls_first == key.descending {
                        text.push_str(if key.nulls_first {
                            " NULLS FIRST"
                        } else {
                            " NULLS LAST"
                        });
                    }
                    text
                })
                .collect();
            match top {
                None => writeln!(f, "{pad}Sort [{}]", items.join(", "))?,
                Some(top) => {
                    let mut line = format!(
                        "{pad}TopK [{}] count={}",
                        items.join(", "),
                        expression(&top.count, None)
                    );
                    if let Some(offset) = &top.offset {
                        let _ = write!(line, " offset={}", expression(offset, None));
                    }
                    writeln!(f, "{line}")?;
                }
            }
            write_node(f, input, child)
        }
        PlanNode::Aggregate {
            input,
            group_by,
            aggregates,
            strategy,
        } => {
            let names = names_of(input);
            let groups: Vec<String> = group_by
                .iter()
                .map(|expr| expression(expr, names.as_deref()))
                .collect();
            let calls: Vec<String> = aggregates
                .iter()
                .map(|aggregate| aggregate_call(aggregate, names.as_deref()))
                .collect();
            let kind = match strategy {
                AggregateStrategy::Hash => "HashAggregate",
                AggregateStrategy::Ordered => "OrderedAggregate",
            };
            writeln!(
                f,
                "{pad}{kind} group=[{}] aggregates=[{}]",
                groups.join(", "),
                calls.join(", ")
            )?;
            write_node(f, input, child)
        }
        PlanNode::Distinct { input } => {
            writeln!(f, "{pad}Distinct")?;
            write_node(f, input, child)
        }
        PlanNode::Join {
            kind,
            left,
            right,
            strategy,
            condition,
            ..
        } => {
            let names = names_of(node);
            let left_names = names_of(left).unwrap_or_default();
            let right_names = names_of(right);
            let kind = match kind {
                JoinKind::Inner => "Join",
                JoinKind::Left => "LeftJoin",
            };
            let mut line = match strategy {
                JoinStrategy::IndexNestedLoop => format!("{pad}{kind} index_nested_loop"),
                JoinStrategy::NestedLoop => format!("{pad}{kind} nested_loop"),
                JoinStrategy::Hash {
                    left_keys,
                    right_keys,
                } => {
                    let pairs: Vec<String> = left_keys
                        .iter()
                        .zip(right_keys)
                        .map(|(l, r)| {
                            format!(
                                "{} = {}",
                                expression(l, Some(&left_names)),
                                expression(r, right_names.as_deref())
                            )
                        })
                        .collect();
                    format!("{pad}{kind} hash [{}]", pairs.join(", "))
                }
            };
            if !condition.is_empty() {
                let text: Vec<String> = condition
                    .iter()
                    .map(|conjunct| expression(conjunct, names.as_deref()))
                    .collect();
                let _ = write!(line, " on {}", text.join(" AND "));
            }
            writeln!(f, "{line}")?;
            write_node(f, left, child)?;
            // The right side's keys read the left row: name its columns while it renders.
            let saved = OUTER_NAMES.with(|outer| outer.replace(left_names));
            let rendered = write_node(f, right, child);
            OUTER_NAMES.with(|outer| outer.replace(saved));
            rendered
        }
        PlanNode::Limit {
            input,
            count,
            offset,
        } => {
            let mut line = format!("{pad}Limit");
            if let Some(count) = count {
                let _ = write!(line, " count={}", expression(count, None));
            }
            if let Some(offset) = offset {
                let _ = write!(line, " offset={}", expression(offset, None));
            }
            writeln!(f, "{line}")?;
            write_node(f, input, child)
        }
        PlanNode::Update {
            input,
            table,
            assignments,
        } => {
            let sets: Vec<String> = assignments
                .iter()
                .map(|assignment| {
                    let name = table.columns.get(assignment.position).map_or_else(
                        || format!("#{}", assignment.position),
                        |column| column.name.clone(),
                    );
                    format!(
                        "{name} = {}",
                        expression(&assignment.value, Some(&table_names(table)))
                    )
                })
                .collect();
            writeln!(
                f,
                "{pad}Update {}.{} set [{}]",
                table.schema,
                table.name,
                sets.join(", ")
            )?;
            write_node(f, input, child)
        }
        PlanNode::Delete { input, table } => {
            writeln!(f, "{pad}Delete {}.{}", table.schema, table.name)?;
            write_node(f, input, child)
        }
        PlanNode::Transaction(control) => match control {
            TransactionControl::Begin => writeln!(f, "{pad}Begin"),
            TransactionControl::Commit => writeln!(f, "{pad}Commit"),
            TransactionControl::Rollback => writeln!(f, "{pad}Rollback"),
            TransactionControl::RollbackTo { name } => writeln!(f, "{pad}RollbackTo {name}"),
            TransactionControl::Savepoint { name } => writeln!(f, "{pad}Savepoint {name}"),
            TransactionControl::Release { name } => writeln!(f, "{pad}Release {name}"),
        },
        PlanNode::Analyze { table: Some(table) } => {
            writeln!(f, "{pad}Analyze {}.{}", table.schema, table.name)
        }
        PlanNode::Analyze { table: None } => writeln!(f, "{pad}Analyze"),
    }
}

/// A scan's table and access path, as `EXPLAIN` prints them after `Scan`.
pub(crate) fn access_summary(table: &BoundTableRef, access: &AccessPath) -> String {
    format!("{} {}", table.name, access_path(access, table))
}

/// The rendering of one plan subtree, in the same format as [`LogicalPlan`]'s `Display`.
pub(crate) fn render(node: &PlanNode) -> String {
    struct Node<'a>(&'a PlanNode);
    impl fmt::Display for Node<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write_node(f, self.0, 0)
        }
    }
    Node(node).to_string()
}

thread_local! {
    /// The left row's column names while a join's right side renders, for `outer.` references.
    static OUTER_NAMES: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// The names of the columns a node produces, for rendering the expressions of the node above it:
/// table columns for a scan, output names for a projection, group expressions and aggregate
/// calls for an aggregation. `None` where a node produces no rows.
fn names_of(node: &PlanNode) -> Option<Vec<String>> {
    match node {
        PlanNode::Scan { table, .. } | PlanNode::Update { table, .. } => Some(table_names(table)),
        // Join outputs qualify every column with its table, since names repeat across tables.
        PlanNode::Join { left, right, .. } => {
            let mut names = qualified_names(left);
            names.extend(qualified_names(right));
            Some(names)
        }
        PlanNode::Filter { input, .. }
        | PlanNode::Sort { input, .. }
        | PlanNode::Distinct { input }
        | PlanNode::Limit { input, .. } => names_of(input),
        PlanNode::Project { input, columns } => {
            let names = names_of(input);
            Some(
                columns
                    .iter()
                    .map(|column| {
                        if column.name.is_empty() {
                            expression(&column.expr, names.as_deref())
                        } else {
                            column.name.clone()
                        }
                    })
                    .collect(),
            )
        }
        PlanNode::Aggregate {
            input,
            group_by,
            aggregates,
            ..
        } => {
            let names = names_of(input);
            Some(
                group_by
                    .iter()
                    .map(|expr| expression(expr, names.as_deref()))
                    .chain(
                        aggregates
                            .iter()
                            .map(|aggregate| aggregate_call(aggregate, names.as_deref())),
                    )
                    .collect(),
            )
        }
        _ => None,
    }
}

/// `table.column` for every column of a join side.
fn qualified_names(node: &PlanNode) -> Vec<String> {
    match node {
        PlanNode::Scan { table, .. } => table
            .columns
            .iter()
            .map(|column| format!("{}.{}", table.name, column.name))
            .collect(),
        PlanNode::Filter { input, .. } => qualified_names(input),
        other => names_of(other).unwrap_or_default(),
    }
}

fn table_names(table: &BoundTableRef) -> Vec<String> {
    table
        .columns
        .iter()
        .map(|column| column.name.clone())
        .collect()
}

/// `COUNT(*)`, `SUM(x)`, `COUNT(DISTINCT x)`.
fn aggregate_call(aggregate: &BoundAggregate, names: Option<&[String]>) -> String {
    let name = match aggregate.function {
        AggregateFunction::Count => "COUNT",
        AggregateFunction::Sum => "SUM",
        AggregateFunction::Avg => "AVG",
        AggregateFunction::Min => "MIN",
        AggregateFunction::Max => "MAX",
    };
    match &aggregate.arg {
        None => format!("{name}(*)"),
        Some(arg) => format!(
            "{name}({}{})",
            if aggregate.distinct { "DISTINCT " } else { "" },
            expression(arg, names)
        ),
    }
}

fn access_path(access: &AccessPath, table: &BoundTableRef) -> String {
    match access {
        AccessPath::FullScan => "FullScan".to_owned(),
        AccessPath::PointLookup { key } => format!("PointLookup {}", tuple(key, table)),
        AccessPath::PrefixRange { prefix } => format!("PrefixRange {}", tuple(prefix, table)),
        AccessPath::Range { lower, upper } => format!(
            "Range {} {}",
            bound("lower", lower.as_ref(), false, table),
            bound("upper", upper.as_ref(), true, table)
        ),
        AccessPath::Index {
            index,
            equal,
            lower,
            upper,
            covering,
        } => {
            let mut text = format!(
                "{} {} {}",
                if index.unique { "UniqueIndex" } else { "Index" },
                index.name,
                index_tuple(equal, index, table)
            );
            let next = index
                .columns
                .get(equal.len())
                .and_then(|&position| table.columns.get(position))
                .map_or("?", |column| column.name.as_str());
            for (bound, upper) in [(lower, false), (upper, true)] {
                if let Some(IndexBound {
                    value,
                    inclusive,
                    alternatives,
                }) = bound
                {
                    for (value, inclusive) in std::iter::once((value, *inclusive)).chain(
                        alternatives
                            .iter()
                            .map(|(value, inclusive)| (value, *inclusive)),
                    ) {
                        let op = match (upper, inclusive) {
                            (false, true) => ">=",
                            (false, false) => ">",
                            (true, true) => "<=",
                            (true, false) => "<",
                        };
                        let _ = write!(
                            text,
                            " {next}{op}{}",
                            expression(value, Some(&table_names(table)))
                        );
                    }
                }
            }
            if *covering {
                text.push_str(" covering");
            }
            text
        }
    }
}

/// `[name: value, ...]`, naming each value by the index column it binds.
pub(super) fn index_tuple(
    values: &[BoundExpr],
    index: &BoundIndex,
    table: &BoundTableRef,
) -> String {
    let parts: Vec<String> = index
        .columns
        .iter()
        .filter_map(|&position| table.columns.get(position))
        .zip(values)
        .map(|(column, value)| {
            format!(
                "{}: {}",
                column.name,
                expression(value, Some(&table_names(table)))
            )
        })
        .collect();
    format!("[{}]", parts.join(", "))
}

/// `lower>=[...]`, `lower>[...]`, `upper<=[...]`, `upper<[...]`, or `lower=unbounded`.
fn bound(name: &str, bound: Option<&KeyBound>, upper: bool, table: &BoundTableRef) -> String {
    match bound {
        None => format!("{name}=unbounded"),
        Some(bound) => {
            let op = match (upper, bound.inclusive) {
                (false, true) => ">=",
                (false, false) => ">",
                (true, true) => "<=",
                (true, false) => "<",
            };
            let mut text = format!("{name}{op}{}", tuple(&bound.values, table));
            // Parameter alternatives for the last element; the tightest is used at execution.
            for (value, inclusive) in &bound.alternatives {
                let op = match (upper, inclusive) {
                    (false, true) => ">=",
                    (false, false) => ">",
                    (true, true) => "<=",
                    (true, false) => "<",
                };
                let _ = write!(
                    text,
                    " {name}{op}{}",
                    expression(value, Some(&table_names(table)))
                );
            }
            text
        }
    }
}

/// `[name: value, ...]`, naming each value by the primary-key column it binds.
fn tuple(values: &[BoundExpr], table: &BoundTableRef) -> String {
    let names = table
        .primary_key
        .iter()
        .filter_map(|&position| table.columns.get(position));
    let parts: Vec<String> = names
        .zip(values)
        .map(|(column, value)| {
            format!(
                "{}: {}",
                column.name,
                expression(value, Some(&table_names(table)))
            )
        })
        .collect();
    format!("[{}]", parts.join(", "))
}

/// Renders an expression. Columns print by name when the input's names are given, else by
/// position.
fn expression(expr: &BoundExpr, table: Option<&[String]>) -> String {
    match &expr.kind {
        BoundExprKind::Literal(literal) => value(literal),
        BoundExprKind::Parameter(index) => format!("${}", index + 1),
        BoundExprKind::Column(position) => table
            .and_then(|names| names.get(*position))
            .map_or_else(|| format!("#{position}"), Clone::clone),
        BoundExprKind::Aggregate(index) => format!("aggregate#{index}"),
        BoundExprKind::OuterColumn(position) => OUTER_NAMES.with(|names| {
            names.borrow().get(*position).map_or_else(
                || format!("outer#{position}"),
                |name| {
                    if name.contains('.') {
                        name.clone()
                    } else {
                        format!("outer.{name}")
                    }
                },
            )
        }),
        BoundExprKind::Not(inner) => format!("NOT {}", expression(inner, table)),
        BoundExprKind::Negate(inner) => format!("-{}", expression(inner, table)),
        BoundExprKind::Binary { op, left, right } => format!(
            "({} {} {})",
            expression(left, table),
            operator(*op),
            expression(right, table)
        ),
        BoundExprKind::IsNull { operand, negated } => format!(
            "({} IS {}NULL)",
            expression(operand, table),
            if *negated { "NOT " } else { "" }
        ),
        BoundExprKind::Widen(inner) => {
            format!("widen<{}>({})", sql_type(expr.ty), expression(inner, table))
        }
    }
}

fn value(value: &Value) -> String {
    match value {
        Value::Null => "NULL".to_owned(),
        Value::Boolean(true) => "TRUE".to_owned(),
        Value::Boolean(false) => "FALSE".to_owned(),
        Value::Int8(n) => n.to_string(),
        Value::Int16(n) => n.to_string(),
        Value::Int32(n) => n.to_string(),
        Value::Int64(n) => n.to_string(),
        Value::UInt64(n) => n.to_string(),
        Value::Float32(n) => format!("{n:?}"),
        Value::Float64(n) => format!("{n:?}"),
        Value::Text(text) => format!("'{}'", text.replace('\'', "''")),
        Value::Blob(bytes) => {
            let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
            format!("X'{hex}'")
        }
    }
}

fn operator(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Or => "OR",
        BinaryOp::And => "AND",
        BinaryOp::Eq => "=",
        BinaryOp::NotEq => "<>",
        BinaryOp::Lt => "<",
        BinaryOp::LtEq => "<=",
        BinaryOp::Gt => ">",
        BinaryOp::GtEq => ">=",
        BinaryOp::Concat => "||",
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::Rem => "%",
    }
}

fn sql_type(ty: SqlType) -> &'static str {
    match ty {
        SqlType::Null => "NULL",
        SqlType::Known(data_type) => type_name(data_type),
    }
}

fn type_name(data_type: DataType) -> &'static str {
    match data_type {
        DataType::Boolean => "BOOLEAN",
        DataType::Int8 => "TINYINT",
        DataType::Int16 => "SMALLINT",
        DataType::Int32 => "INT",
        DataType::Int64 => "BIGINT",
        DataType::UInt64 => "UBIGINT",
        DataType::Float32 => "REAL",
        DataType::Float64 => "DOUBLE",
        DataType::Text => "TEXT",
        DataType::Blob => "BLOB",
    }
}
