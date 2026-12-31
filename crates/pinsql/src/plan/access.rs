// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Access path selection. The rules, in order:
//!
//! 1. Split the WHERE clause into its top-level AND conjuncts.
//! 2. A conjunct is a *key comparison* when it is `column op value`, in either operand order,
//!    where `op` is `=`, `<`, `<=`, `>` or `>=`, the column side is a bare column, and the
//!    value side is a non-NULL literal or a parameter whose type equals the column's type. Under
//!    a join, an expression of the outer row's columns (with literals and parameters) also
//!    counts as a value: it is evaluated once per outer row.
//!    Everything else is not a key comparison: `<>`, OR, NOT, IS NULL, arithmetic, column-to-
//!    column comparisons, comparisons with NULL, and mismatched or widened types.
//! 3. Equalities on the primary key are consumed in key order while they match. If they cover
//!    the whole key, the path is a `PointLookup`.
//! 4. Otherwise, for the next key column, one lower bound (`>`, `>=`) and one upper bound
//!    (`<`, `<=`) are consumed: the tightest when every bound on that side is a literal (the
//!    implied looser ones are consumed too); when a parameter is among them, all of them, and
//!    the executor picks the tightest once the values are known (see [`bounds`]). With no bound at all, the path is a `PrefixRange` when
//!    some prefix matched, else a `FullScan`. With a bound, the path is a `Range` whose tuples
//!    are the matched prefix followed by the bound value.
//! 5. Every ready secondary index is tried the same way over its own columns: equalities on
//!    its leading columns in index order, then a lower and upper bound as in rule 4 on the next
//!    column (only when the equalities do not already cover every index column). An index
//!    with neither is not a candidate.
//! 6. The candidate that constrains the most is chosen, compared in this order, first
//!    difference wins:
//!    * reads at most one row (a full primary key, or every column of a unique index fixed by
//!      equality);
//!    * more equality columns;
//!    * has a range bound;
//!    * is the primary key (no second lookup per row);
//!    * is a unique index;
//!    * has fewer columns;
//!    * has the lower index id (oldest index), so the choice never depends on catalog order.
//!
//!    This is a fixed preference, not a cost model: it reads no statistics. With statistics
//!    on every table of the statement the planner instead compares estimated costs
//!    ([`Choice::Cost`], `plan/cost.rs`), and also considers the full scan and a full read of each
//!    index.
//! 7. Every conjunct not consumed by the chosen path stays in the residual filter, in its
//!    original order.
//!
//! A consumed conjunct is exactly what its access path enforces, so the residual never needs
//! it again. That is why `=` and range conjuncts are consumed only when their type matches the
//! key column: `pincore` compares keys in the column's own encoding, and matching types make
//! that equal to SQL comparison.

use std::cmp::Ordering;

use crate::ast::BinaryOp;
use crate::binder::{BoundExpr, BoundExprKind, BoundIndex, BoundTableRef, SqlType};
use pincore::relational::Value;

use super::{AccessPath, IndexBound, KeyBound};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Cmp {
    Eq,
    Lt,
    LtEq,
    Gt,
    GtEq,
}

impl Cmp {
    fn from_op(op: BinaryOp) -> Option<Self> {
        Some(match op {
            BinaryOp::Eq => Self::Eq,
            BinaryOp::Lt => Self::Lt,
            BinaryOp::LtEq => Self::LtEq,
            BinaryOp::Gt => Self::Gt,
            BinaryOp::GtEq => Self::GtEq,
            _ => return None,
        })
    }

    /// The operator with its operands swapped: `5 < id` is `id > 5`.
    fn flipped(self) -> Self {
        match self {
            Self::Eq => Self::Eq,
            Self::Lt => Self::Gt,
            Self::LtEq => Self::GtEq,
            Self::Gt => Self::Lt,
            Self::GtEq => Self::LtEq,
        }
    }
}

/// A key comparison: `key column op value`.
struct Comparison {
    column: usize,
    op: Cmp,
    value: BoundExpr,
}

/// Recognizes a conjunct of the form `column op value` that a key bound can enforce.
fn comparison(expr: &BoundExpr, table: &BoundTableRef) -> Option<Comparison> {
    let BoundExprKind::Binary { op, left, right } = &expr.kind else {
        return None;
    };
    let op = Cmp::from_op(*op)?;
    let (column, value, op) = match (&left.kind, &right.kind) {
        (BoundExprKind::Column(column), _) => (*column, right.as_ref(), op),
        (_, BoundExprKind::Column(column)) => (*column, left.as_ref(), op.flipped()),
        _ => return None,
    };
    let column_type = table.columns.get(column)?.data_type;
    let usable = match &value.kind {
        BoundExprKind::Literal(literal) => !matches!(literal, Value::Null),
        BoundExprKind::Parameter(_) => true,
        // An expression of a join's outer row is one value per probe, like a parameter.
        _ => per_probe(value),
    };
    if !usable || value.ty != SqlType::Known(column_type) {
        return None;
    }
    Some(Comparison {
        column,
        op,
        value: value.clone(),
    })
}

/// Whether `expr` reads the outer row of a join and nothing of the scanned table: it then has
/// one value per probe. Only join planning produces such expressions.
fn per_probe(expr: &BoundExpr) -> bool {
    fn walk(expr: &BoundExpr, outer: &mut bool) -> bool {
        match &expr.kind {
            BoundExprKind::OuterColumn(_) => {
                *outer = true;
                true
            }
            BoundExprKind::Literal(_) | BoundExprKind::Parameter(_) => true,
            BoundExprKind::Column(_) | BoundExprKind::Aggregate(_) => false,
            BoundExprKind::Not(inner)
            | BoundExprKind::Negate(inner)
            | BoundExprKind::Widen(inner)
            | BoundExprKind::IsNull { operand: inner, .. } => walk(inner, outer),
            BoundExprKind::Binary { left, right, .. } => walk(left, outer) && walk(right, outer),
        }
    }
    let mut outer = false;
    walk(expr, &mut outer) && outer
}

/// Splits a predicate into its top-level AND conjuncts, left to right.
pub(super) fn split_conjuncts(expr: BoundExpr, out: &mut Vec<BoundExpr>) {
    match expr.kind {
        BoundExprKind::Binary {
            op: BinaryOp::And,
            left,
            right,
        } => {
            split_conjuncts(*left, out);
            split_conjuncts(*right, out);
        }
        kind => out.push(BoundExpr {
            kind,
            ty: expr.ty,
            nullable: expr.nullable,
            span: expr.span,
        }),
    }
}

/// Puts the conjuncts that cannot fail first, keeping the written order within each group.
/// A row a guard such as `d <> 0` rejects is then never given to `x / d`, wherever the two
/// were written (WHERE or an inner join's ON) and whatever order a costed plan joins the
/// tables in, as long as both run at the same scan or join.
pub(super) fn infallible_first(conjuncts: &mut [BoundExpr]) {
    conjuncts.sort_by_key(may_fail);
}

/// Whether evaluating `expr` can raise an error: integer arithmetic can overflow or divide by
/// zero, and a concatenation can outgrow the value limit. Comparisons, NOT, IS NULL and the
/// lossless widenings of already-checked operands cannot.
pub(super) fn may_fail(expr: &BoundExpr) -> bool {
    match &expr.kind {
        BoundExprKind::Literal(_)
        | BoundExprKind::Parameter(_)
        | BoundExprKind::Column(_)
        | BoundExprKind::OuterColumn(_)
        | BoundExprKind::Aggregate(_) => false,
        BoundExprKind::Negate(_) => true,
        BoundExprKind::Not(operand)
        | BoundExprKind::Widen(operand)
        | BoundExprKind::IsNull { operand, .. } => may_fail(operand),
        BoundExprKind::Binary { op, left, right } => {
            matches!(
                op,
                BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Rem
                    | BinaryOp::Concat
            ) || may_fail(left)
                || may_fail(right)
        }
    }
}

/// Joins conjuncts with AND, left to right, as a balanced tree: `n` conjuncts add about
/// `log2(n)` levels, where a left-deep chain would add `n` and could overflow the stack of
/// every recursive walk over the tree. The parser bounds the height of what it builds, and a
/// balanced tree a user wrote stays within a few levels of that. Evaluation order is kept.
/// `None` for no conjuncts.
pub(super) fn and_all(conjuncts: Vec<BoundExpr>) -> Option<BoundExpr> {
    let mut level = conjuncts;
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut items = level.into_iter();
        while let Some(left) = items.next() {
            next.push(match items.next() {
                Some(right) => and(left, right),
                None => left,
            });
        }
        level = next;
    }
    level.pop()
}

fn and(left: BoundExpr, right: BoundExpr) -> BoundExpr {
    let span = left.span;
    BoundExpr {
        nullable: left.nullable || right.nullable,
        kind: BoundExprKind::Binary {
            op: BinaryOp::And,
            left: Box::new(left),
            right: Box::new(right),
        },
        ty: crate::binder::SqlType::Known(pincore::relational::DataType::Boolean),
        span,
    }
}

/// The index of the first unused comparison on `column` whose operator is in `ops`.
fn find(found: &[Option<Comparison>], used: &[bool], column: usize, ops: &[Cmp]) -> Option<usize> {
    found.iter().enumerate().find_map(|(index, candidate)| {
        let candidate = candidate.as_ref()?;
        (!used[index] && candidate.column == column && ops.contains(&candidate.op)).then_some(index)
    })
}

/// A candidate access path, the conjuncts it consumes, and its rank (rule 6).
struct Candidate {
    access: AccessPath,
    used: Vec<bool>,
    rank: Rank,
}

/// Rule 6, as a tuple compared lexicographically: greater is preferred.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct Rank {
    single_row: bool,
    equalities: usize,
    ranged: bool,
    primary: bool,
    unique: bool,
    fewer_columns: std::cmp::Reverse<usize>,
    older: std::cmp::Reverse<u64>,
}

/// How [`choose`] picks among the candidate paths.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Choice {
    /// Rule 6: the candidate that constrains the most. Reads no statistics.
    Rules,
    /// The candidate with the lowest estimated cost (`plan/cost.rs`), counting the full scan
    /// and an unconstrained read of every index as candidates too.
    Cost,
    /// Candidate `n` of the cost candidates, in the order [`candidates`] lists them. Used to plan
    /// every alternative and keep the cheapest whole plan.
    Candidate(usize),
}

/// Chooses the access path for a table and the conjuncts of its filter. Returns the path and
/// the residual predicates that must still be applied to the rows it produces.
///
/// `needed`, when known, are the table's columns the statement reads: [`Choice::Cost`] prices an
/// index whose entries hold them all as a covering read.
pub(super) fn choose(
    table: &BoundTableRef,
    conjuncts: Vec<BoundExpr>,
    choice: Choice,
    needed: Option<&[bool]>,
) -> (AccessPath, Vec<BoundExpr>) {
    let found: Vec<Option<Comparison>> = conjuncts
        .iter()
        .map(|conjunct| comparison(conjunct, table))
        .collect();

    let picked = match choice {
        Choice::Rules => {
            let mut best = primary(table, &found);
            for index in table.indexes.iter() {
                if let Some(candidate) = secondary(index, &found)
                    && best.as_ref().is_none_or(|best| candidate.rank > best.rank)
                {
                    best = Some(candidate);
                }
            }
            best
        }
        Choice::Cost => {
            let all = candidates(table, &found);
            // A path that reads at most one row cannot be beaten.
            let single = all.iter().position(|c| c.rank.single_row);
            let index = single.or_else(|| {
                let residual = |candidate: &Candidate| {
                    candidate.used.iter().filter(|used| !**used).count() as f64
                };
                let cost = |candidate: &Candidate| {
                    let estimate = match (&candidate.access, needed) {
                        (AccessPath::Index { index, .. }, Some(needed))
                            if covers(table, index, needed) =>
                        {
                            let mut covered = candidate.access.clone();
                            if let AccessPath::Index { covering, .. } = &mut covered {
                                *covering = true;
                            }
                            super::cost::scan(table, &covered)
                        }
                        (access, _) => super::cost::scan(table, access),
                    };
                    estimate.total + estimate.rows * residual(candidate) * super::cost::PREDICATE
                };
                (0..all.len()).min_by(|&a, &b| {
                    cost(&all[a])
                        .partial_cmp(&cost(&all[b]))
                        .unwrap_or(Ordering::Equal)
                        .then(a.cmp(&b))
                })
            });
            index.and_then(|index| all.into_iter().nth(index))
        }
        Choice::Candidate(n) => candidates(table, &found).into_iter().nth(n),
    };
    let (access, used) = match picked {
        Some(candidate) => (candidate.access, candidate.used),
        None => (AccessPath::FullScan, vec![false; conjuncts.len()]),
    };
    let residual = conjuncts
        .into_iter()
        .zip(used)
        .filter_map(|(conjunct, used)| (!used).then_some(conjunct))
        .collect();
    (access, residual)
}

/// Whether the entries of `index` hold every `needed` column: the index columns and the
/// primary key.
fn covers(table: &BoundTableRef, index: &BoundIndex, needed: &[bool]) -> bool {
    needed.iter().enumerate().all(|(position, &read)| {
        !read || index.columns.contains(&position) || table.primary_key.contains(&position)
    })
}

/// Whether the rules find a path that reads at most one row: equalities on the whole primary
/// key, or on every column of a unique index. Such a path is always the cheapest, so the planner
/// takes it without costing anything. Allocates nothing.
pub(super) fn single_row(table: &BoundTableRef, conjuncts: &[BoundExpr]) -> bool {
    let mut equal = [false; 64];
    for conjunct in conjuncts {
        if let Some(found) = comparison(conjunct, table)
            && found.op == Cmp::Eq
            && let Some(slot) = equal.get_mut(found.column)
        {
            *slot = true;
        }
    }
    let covered = |columns: &[usize]| {
        !columns.is_empty()
            && columns
                .iter()
                .all(|&c| equal.get(c).copied().unwrap_or(false))
    };
    covered(&table.primary_key)
        || table
            .indexes
            .iter()
            .any(|index| index.unique && covered(&index.columns))
}

/// What the search needs to know about the candidates [`Choice::Candidate`] can name.
pub(super) struct CandidateCosts {
    /// One entry per candidate, in [`Choice::Candidate`] order: the estimated cost of the scan
    /// and its residual filter as if an index path were covering (a lower bound), the same
    /// without covering (what it costs at worst), and whether the candidate is a full index read
    /// (useful only for the order it yields).
    pub(super) costs: Vec<(f64, f64, bool)>,
}

/// The candidates [`Choice::Candidate`] can name for `table` and `conjuncts`, with their costs.
pub(super) fn candidate_costs(table: &BoundTableRef, conjuncts: &[BoundExpr]) -> CandidateCosts {
    let found: Vec<Option<Comparison>> = conjuncts
        .iter()
        .map(|conjunct| comparison(conjunct, table))
        .collect();
    let all = candidates(table, &found);
    let costs = all
        .iter()
        .map(|candidate| {
            let residual = candidate.used.iter().filter(|used| !**used).count() as f64;
            let plain = super::cost::scan(table, &candidate.access);
            let filter = plain.rows * residual * super::cost::PREDICATE;
            let mut covering = candidate.access.clone();
            let full_read = match &mut covering {
                AccessPath::Index {
                    covering,
                    equal,
                    lower,
                    upper,
                    ..
                } => {
                    *covering = true;
                    equal.is_empty() && lower.is_none() && upper.is_none()
                }
                _ => false,
            };
            let lower = super::cost::scan(table, &covering).total + filter;
            (lower, plain.total + filter, full_read)
        })
        .collect();
    CandidateCosts { costs }
}

/// Every path the cost model may choose: the primary-key candidate, each index candidate (rules
/// 3 to 5), the full scan, and a full read of every index (which yields index order, for
/// `ORDER BY ... LIMIT` and grouping).
fn candidates(table: &BoundTableRef, found: &[Option<Comparison>]) -> Vec<Candidate> {
    let mut all = Vec::new();
    all.extend(primary(table, found));
    all.extend(
        table
            .indexes
            .iter()
            .filter_map(|index| secondary(index, found)),
    );
    let unused = || vec![false; found.len()];
    let rank = |primary: bool, unique: bool, columns: usize, id: u64| Rank {
        single_row: false,
        equalities: 0,
        ranged: false,
        primary,
        unique,
        fewer_columns: std::cmp::Reverse(columns),
        older: std::cmp::Reverse(id),
    };
    all.push(Candidate {
        access: AccessPath::FullScan,
        used: unused(),
        rank: rank(true, true, table.primary_key.len(), 0),
    });
    for index in table.indexes.iter() {
        all.push(Candidate {
            access: AccessPath::Index {
                index: index.clone(),
                equal: Vec::new(),
                lower: None,
                upper: None,
                covering: false,
            },
            used: unused(),
            rank: rank(false, index.unique, index.columns.len(), index.id.get()),
        });
    }
    all
}

/// Equalities on `columns` in order, while they match (rules 3 and 5).
fn equalities(
    found: &[Option<Comparison>],
    used: &mut [bool],
    columns: &[usize],
) -> Vec<BoundExpr> {
    let mut prefix = Vec::new();
    for &column in columns {
        let Some(index) = find(found, used, column, &[Cmp::Eq]) else {
            break;
        };
        used[index] = true;
        prefix.push(value_of(found, index));
    }
    prefix
}

/// The chosen bound on one side and, when parameters are involved, the other bounds on that
/// side for the executor to choose between.
type Side = (usize, Vec<usize>);

/// The tightest unused lower and upper bound on `column`, marked used.
///
/// When every candidate bound on a side is a literal, the tightest one is chosen (largest
/// lower, smallest upper; on a tie the exclusive operator) and the bounds it implies are
/// consumed too, since the range already enforces them. If any candidate on a side is a
/// parameter, its value is unknown at plan time: every candidate is consumed, the first as
/// the bound and the rest as alternatives, and the executor uses the tightest of them. All
/// have the column's type (rule 2), so the executor can always compare them.
fn bounds(
    found: &[Option<Comparison>],
    used: &mut [bool],
    column: usize,
) -> (Option<Side>, Option<Side>) {
    let lower = tightest(
        found,
        used,
        column,
        &[Cmp::Gt, Cmp::GtEq],
        Ordering::Greater,
    );
    let upper = tightest(found, used, column, &[Cmp::Lt, Cmp::LtEq], Ordering::Less);
    (lower, upper)
}

/// See [`bounds`]. `tighter` is the ordering of a value that narrows this side.
fn tightest(
    found: &[Option<Comparison>],
    used: &mut [bool],
    column: usize,
    ops: &[Cmp],
    tighter: Ordering,
) -> Option<Side> {
    let candidates: Vec<usize> = (0..found.len())
        .filter(|&index| {
            found[index].as_ref().is_some_and(|candidate| {
                !used[index] && candidate.column == column && ops.contains(&candidate.op)
            })
        })
        .collect();
    let first = *candidates.first()?;
    let literal = |index: usize| match &found[index].as_ref()?.value.kind {
        BoundExprKind::Literal(value) => Some(value),
        _ => None,
    };
    if candidates.iter().any(|&index| literal(index).is_none()) {
        for &index in &candidates {
            used[index] = true;
        }
        return Some((first, candidates[1..].to_vec()));
    }
    let mut best = first;
    for &index in &candidates[1..] {
        let (Some(value), Some(current)) = (literal(index), literal(best)) else {
            continue;
        };
        let narrows = match value.as_ref().compare(current.as_ref()) {
            Ok(order) if order == tighter => true,
            // Equal values: the exclusive operator excludes the bound itself.
            Ok(Ordering::Equal) => !is_inclusive(found, index) && is_inclusive(found, best),
            Ok(_) => false,
            // Types are checked by `comparison`; never guess on a mismatch.
            Err(_) => {
                used[first] = true;
                return Some((first, Vec::new()));
            }
        };
        if narrows {
            best = index;
        }
    }
    // The chosen bound implies every other literal bound on this side.
    for &index in &candidates {
        used[index] = true;
    }
    Some((best, Vec::new()))
}

/// The primary-key candidate (rules 3 and 4), or `None` when it constrains nothing.
fn primary(table: &BoundTableRef, found: &[Option<Comparison>]) -> Option<Candidate> {
    let key = &*table.primary_key;
    if key.is_empty() {
        return None;
    }
    let mut used = vec![false; found.len()];
    let prefix = equalities(found, &mut used, key);
    let equalities = prefix.len();
    let (access, ranged) = if prefix.len() == key.len() {
        (AccessPath::PointLookup { key: prefix }, false)
    } else {
        let (lower, upper) = bounds(found, &mut used, key[prefix.len()]);
        if lower.is_none() && upper.is_none() {
            if prefix.is_empty() {
                return None;
            }
            (AccessPath::PrefixRange { prefix }, false)
        } else {
            let side = |bound: Option<Side>| match bound {
                Some((index, rest)) => Some(KeyBound {
                    values: with_tail(&prefix, value_of(found, index)),
                    inclusive: is_inclusive(found, index),
                    alternatives: alternatives(found, &rest),
                }),
                None => (!prefix.is_empty()).then(|| KeyBound {
                    values: prefix.clone(),
                    inclusive: true,
                    alternatives: Vec::new(),
                }),
            };
            let access = AccessPath::Range {
                lower: side(lower),
                upper: side(upper),
            };
            (access, true)
        }
    };
    let rank = Rank {
        single_row: access.is_unique_lookup(),
        equalities,
        ranged,
        primary: true,
        unique: true,
        fewer_columns: std::cmp::Reverse(key.len()),
        older: std::cmp::Reverse(0),
    };
    Some(Candidate { access, used, rank })
}

/// The candidate for one secondary index (rule 5), or `None` when it constrains nothing.
fn secondary(index: &BoundIndex, found: &[Option<Comparison>]) -> Option<Candidate> {
    let columns = &*index.columns;
    let mut used = vec![false; found.len()];
    let equal = equalities(found, &mut used, columns);
    let (lower, upper) = if equal.len() < columns.len() {
        bounds(found, &mut used, columns[equal.len()])
    } else {
        (None, None)
    };
    if equal.is_empty() && lower.is_none() && upper.is_none() {
        return None;
    }
    let side = |bound: Option<Side>| {
        bound.map(|(position, rest)| IndexBound {
            value: value_of(found, position),
            inclusive: is_inclusive(found, position),
            alternatives: alternatives(found, &rest),
        })
    };
    let ranged = lower.is_some() || upper.is_some();
    let equalities = equal.len();
    let access = AccessPath::Index {
        index: index.clone(),
        equal,
        lower: side(lower),
        upper: side(upper),
        covering: false,
    };
    let rank = Rank {
        single_row: access.is_unique_lookup(),
        equalities,
        ranged,
        primary: false,
        unique: index.unique,
        fewer_columns: std::cmp::Reverse(columns.len()),
        older: std::cmp::Reverse(index.id.get()),
    };
    Some(Candidate { access, used, rank })
}

fn value_of(found: &[Option<Comparison>], index: usize) -> BoundExpr {
    found[index]
        .as_ref()
        .map(|comparison| comparison.value.clone())
        .expect("index refers to a key comparison")
}

/// Values and inclusiveness of the comparisons at `indexes`.
fn alternatives(found: &[Option<Comparison>], indexes: &[usize]) -> Vec<(BoundExpr, bool)> {
    indexes
        .iter()
        .map(|&index| (value_of(found, index), is_inclusive(found, index)))
        .collect()
}

/// Whether the comparison at `index` includes its bound (`>=` or `<=`).
fn is_inclusive(found: &[Option<Comparison>], index: usize) -> bool {
    matches!(
        found[index].as_ref().map(|comparison| comparison.op),
        Some(Cmp::GtEq | Cmp::LtEq)
    )
}

fn with_tail(prefix: &[BoundExpr], value: BoundExpr) -> Vec<BoundExpr> {
    let mut values = prefix.to_vec();
    values.push(value);
    values
}
