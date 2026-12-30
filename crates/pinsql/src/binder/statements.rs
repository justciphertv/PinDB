// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Statement binding: DDL, DML and transaction pass-through.

use pincore::relational::{
    CheckExpr, CheckOp, Column, DataType, ForeignKeyDefinition, IndexDefinition,
    ReferentialAction as Action, TableConstraints, TableDefinition, Value,
};

use super::Binder;
use super::DEFAULT_SCHEMA;
use super::aggregate::{equivalent, group_space};
use super::check_name;
use super::expr::{Pre, Scope, ScopeTable, type_name};
use super::types::{
    BoundAggregation, BoundAssignment, BoundCreateIndex, BoundCreateTable, BoundDelete,
    BoundDropIndex, BoundDropTable, BoundExpr, BoundExprKind, BoundInsert, BoundJoin, BoundOrder,
    BoundProjection, BoundSelect, BoundStatementKind, BoundTableRef, BoundUpdate, ObjectId,
    SqlType,
};
use crate::ast::{
    BinaryOp, ConstraintKind, CreateIndex, CreateTable, Delete, DropIndex, DropTable, Expr,
    ExprKind, ForeignKeyClause, Ident, Insert, JoinKind, Literal, ReferentialAction, Select,
    SelectItem, Statement, TableName, TypeName, UnaryOp, Update,
};
use crate::{Error, ErrorKind, Result, Span};

fn data_type_of(type_name: TypeName) -> DataType {
    match type_name {
        TypeName::Boolean => DataType::Boolean,
        TypeName::TinyInt => DataType::Int8,
        TypeName::SmallInt => DataType::Int16,
        TypeName::Integer => DataType::Int32,
        TypeName::BigInt => DataType::Int64,
        TypeName::UBigInt => DataType::UInt64,
        TypeName::Real => DataType::Float32,
        TypeName::Double => DataType::Float64,
        TypeName::Text => DataType::Text,
        TypeName::Blob => DataType::Blob,
    }
}

impl Binder<'_> {
    pub(crate) fn statement(&mut self, statement: &Statement) -> Result<BoundStatementKind> {
        Ok(match statement {
            Statement::CreateTable(create) => {
                BoundStatementKind::CreateTable(Box::new(self.create_table(create)?))
            }
            Statement::DropTable(drop) => BoundStatementKind::DropTable(self.drop_table(drop)?),
            Statement::CreateIndex(create) => {
                BoundStatementKind::CreateIndex(Box::new(self.create_index(create)?))
            }
            Statement::DropIndex(drop) => BoundStatementKind::DropIndex(self.drop_index(drop)?),
            Statement::Insert(insert) => BoundStatementKind::Insert(Box::new(self.insert(insert)?)),
            Statement::Select(select) => BoundStatementKind::Select(Box::new(self.select(select)?)),
            Statement::Update(update) => BoundStatementKind::Update(Box::new(self.update(update)?)),
            Statement::Delete(delete) => BoundStatementKind::Delete(Box::new(self.delete(delete)?)),
            Statement::Begin { .. } => BoundStatementKind::Begin,
            Statement::Commit { .. } => BoundStatementKind::Commit,
            Statement::Rollback { savepoint, .. } => BoundStatementKind::Rollback {
                savepoint: savepoint.as_ref().map(|name| name.name.clone()),
            },
            Statement::Savepoint { name, .. } => BoundStatementKind::Savepoint {
                name: name.name.clone(),
            },
            Statement::Release { name, .. } => BoundStatementKind::Release {
                name: name.name.clone(),
            },
            Statement::Explain {
                statement, mode, ..
            } => BoundStatementKind::Explain {
                inner: Box::new(self.statement(statement)?),
                mode: *mode,
            },
            Statement::Analyze { table, .. } => BoundStatementKind::Analyze(match table {
                Some(table) => Some(self.resolve_table(table)?),
                None => None,
            }),
        })
    }

    /// Validates the schema and table names and applies the `public` default.
    fn qualified_name<'t>(&self, table: &'t TableName) -> Result<(&'t str, &'t str)> {
        let schema = match &table.schema {
            Some(schema) => {
                check_name(schema)?;
                schema.name.as_str()
            }
            None => DEFAULT_SCHEMA,
        };
        check_name(&table.name)?;
        Ok((schema, table.name.name.as_str()))
    }

    /// Records that the statement depends on this table version.
    pub(crate) fn depend(&mut self, table: &BoundTableRef) {
        if !self.dependencies.contains(&table.stamp) {
            self.dependencies.push(table.stamp.clone());
        }
    }

    /// The error for a table that does not resolve. It names a missing schema when that is the
    /// cause.
    fn unknown_table(&mut self, schema: &str, name: &str, span: Span) -> Result<Error> {
        let message = if self.catalog.schema_exists(schema)? {
            format!("table `{name}` does not exist")
        } else {
            format!("schema `{schema}` does not exist")
        };
        Ok(Error::at(ErrorKind::UnknownTable, span, message))
    }

    fn resolve_table(&mut self, table: &TableName) -> Result<BoundTableRef> {
        let (schema, name) = self.qualified_name(table)?;
        match self.catalog.table(schema, name)? {
            Some(found) => {
                self.depend(&found);
                Ok(found)
            }
            None => Err(self.unknown_table(schema, name, table.span)?),
        }
    }

    fn table_column(table: &BoundTableRef, ident: &Ident) -> Result<usize> {
        table.column_position(&ident.name).ok_or_else(|| {
            Error::at(
                ErrorKind::UnknownColumn,
                ident.span,
                format!(
                    "column `{}` does not exist in table `{}`",
                    ident.name, table.name
                ),
            )
        })
    }

    fn create_table(&mut self, create: &CreateTable) -> Result<BoundCreateTable> {
        let (schema, name) = self.qualified_name(&create.table)?;
        if !self.catalog.schema_exists(schema)? {
            return Err(Error::at(
                ErrorKind::UnknownTable,
                create.table.span,
                format!("schema `{schema}` does not exist"),
            ));
        }
        let mut already_exists = false;
        if let Some(existing) = self.catalog.table(schema, name)? {
            if !create.if_not_exists {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    create.table.name.span,
                    format!("table `{name}` already exists"),
                ));
            }
            self.depend(&existing);
            already_exists = true;
        }
        let definition = self.table_definition(create)?;
        let constraints = self.table_constraints(create, schema, name, &definition)?;
        Ok(BoundCreateTable {
            schema: schema.to_owned(),
            name: name.to_owned(),
            if_not_exists: create.if_not_exists,
            already_exists,
            definition,
            constraints,
        })
    }

    /// Binds UNIQUE, CHECK and FOREIGN KEY constraints. Unnamed constraints get PostgreSQL-style
    /// names: `table_cols_key`, `table_cols_fkey`, `table_col_check` (column-level CHECK) or
    /// `table_check`, with a number appended on a repeat.
    fn table_constraints(
        &mut self,
        create: &CreateTable,
        schema: &str,
        name: &str,
        definition: &TableDefinition,
    ) -> Result<TableConstraints> {
        let mut constraints = TableConstraints::new();
        let mut taken = ConstraintNames::default();
        let columns_of = |list: &[Ident]| -> Result<Vec<usize>> {
            let mut positions = Vec::with_capacity(list.len());
            for ident in list {
                let position = definition.column_position(&ident.name).ok_or_else(|| {
                    Error::at(
                        ErrorKind::UnknownColumn,
                        ident.span,
                        format!("column `{}` does not exist", ident.name),
                    )
                })?;
                if positions.contains(&position) {
                    return Err(Error::at(
                        ErrorKind::Semantic,
                        ident.span,
                        format!("column `{}` appears twice in a constraint", ident.name),
                    ));
                }
                positions.push(position);
            }
            Ok(positions)
        };
        for constraint in &create.constraints {
            let explicit = match &constraint.name {
                Some(ident) => {
                    check_name(ident)?;
                    Some(ident.name.clone())
                }
                None => None,
            };
            match &constraint.kind {
                ConstraintKind::Unique(list) => {
                    let positions = columns_of(list)?;
                    for (ident, &position) in list.iter().zip(&positions) {
                        let data_type = definition.columns()[position].data_type();
                        if !data_type.can_key() {
                            return Err(Error::at(
                                ErrorKind::Semantic,
                                ident.span,
                                format!(
                                    "column `{}` of type {} cannot be in a UNIQUE constraint",
                                    ident.name,
                                    type_name(data_type)
                                ),
                            ));
                        }
                    }
                    let name =
                        constraint_name(explicit, name, list, "key", constraint.span, &mut taken)?;
                    constraints = constraints.unique(name, positions);
                }
                ConstraintKind::Check(expr) => {
                    let column = column_level_check(create, constraint.span);
                    let label: Vec<Ident> = column.into_iter().cloned().collect();
                    let check_name = constraint_name(
                        explicit,
                        name,
                        &label,
                        "check",
                        constraint.span,
                        &mut taken,
                    )?;
                    let table = BoundTableRef::new(schema, name, ObjectId::new(0), definition);
                    let pre = self.expr(
                        expr,
                        Scope {
                            table: Some(&table),
                            ..Scope::NONE
                        },
                    )?;
                    let bound = self.default_pre(pre)?;
                    if !matches!(bound.ty, SqlType::Null | SqlType::Known(DataType::Boolean)) {
                        return Err(Error::at(
                            ErrorKind::TypeMismatch,
                            expr.span,
                            "CHECK expression must be BOOLEAN",
                        ));
                    }
                    constraints = constraints.check(check_name, lower_check(&bound)?);
                }
                ConstraintKind::ForeignKey(clause) => {
                    let positions = columns_of(&clause.columns)?;
                    let fk_name = constraint_name(
                        explicit,
                        name,
                        &clause.columns,
                        "fkey",
                        constraint.span,
                        &mut taken,
                    )?;
                    let (parent_schema, parent_table) =
                        self.foreign_key_target(clause, schema, name, definition, &positions)?;
                    let action = |action: ReferentialAction| match action {
                        ReferentialAction::NoAction => Action::NoAction,
                        ReferentialAction::Restrict => Action::Restrict,
                    };
                    constraints = constraints.foreign_key(ForeignKeyDefinition {
                        name: fk_name,
                        columns: positions,
                        parent_schema,
                        parent_table,
                        on_delete: action(clause.on_delete),
                        on_update: action(clause.on_update),
                    });
                }
            }
        }
        Ok(constraints)
    }

    /// Resolves a foreign key's parent and checks that it references the parent's primary key
    /// with columns of the same types.
    fn foreign_key_target(
        &mut self,
        clause: &ForeignKeyClause,
        schema: &str,
        name: &str,
        definition: &TableDefinition,
        positions: &[usize],
    ) -> Result<(String, String)> {
        let (parent_schema, parent_name) = self.qualified_name(&clause.parent)?;
        let parent = if parent_schema == schema && parent_name == name {
            BoundTableRef::new(schema, name, ObjectId::new(0), definition)
        } else {
            let parent = self.resolve_table(&clause.parent)?;
            self.depend(&parent);
            parent
        };
        if let Some(list) = &clause.parent_columns {
            let mut referenced = Vec::with_capacity(list.len());
            for ident in list {
                referenced.push(parent.column_position(&ident.name).ok_or_else(|| {
                    Error::at(
                        ErrorKind::UnknownColumn,
                        ident.span,
                        format!("column `{}` does not exist in `{parent_name}`", ident.name),
                    )
                })?);
            }
            if referenced != *parent.primary_key {
                return Err(Error::at(
                    ErrorKind::Unsupported,
                    clause.parent.span,
                    "a foreign key must reference the parent's primary key columns, in key order; \
                     references to other UNIQUE columns are not supported yet",
                ));
            }
        }
        if positions.len() != parent.primary_key.len() {
            return Err(Error::at(
                ErrorKind::Semantic,
                clause.parent.span,
                format!(
                    "foreign key has {} columns but the primary key of `{parent_name}` has {}",
                    positions.len(),
                    parent.primary_key.len()
                ),
            ));
        }
        for ((ident, &child), &key) in clause
            .columns
            .iter()
            .zip(positions)
            .zip(&*parent.primary_key)
        {
            let child_type = definition.columns()[child].data_type();
            let parent_type = parent.columns[key].data_type;
            if child_type != parent_type {
                return Err(Error::at(
                    ErrorKind::TypeMismatch,
                    ident.span,
                    format!(
                        "foreign key column `{}` is {} but the referenced column `{}` is {}",
                        ident.name,
                        type_name(child_type),
                        parent.columns[key].name,
                        type_name(parent_type)
                    ),
                ));
            }
        }
        Ok((parent_schema.to_owned(), parent_name.to_owned()))
    }

    fn table_definition(&mut self, create: &CreateTable) -> Result<TableDefinition> {
        let defs = &create.columns;
        let mut names: Vec<&str> = Vec::with_capacity(defs.len());
        for def in defs {
            check_name(&def.name)?;
            if names.contains(&def.name.name.as_str()) {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    def.name.span,
                    format!("duplicate column `{}`", def.name.name),
                ));
            }
            names.push(&def.name.name);
        }

        // Exactly one key declaration: a column-level PRIMARY KEY, or one table-level list.
        let column_keys: Vec<usize> = defs
            .iter()
            .enumerate()
            .filter(|(_, def)| def.primary_key)
            .map(|(position, _)| position)
            .collect();
        if let Some(&second) = column_keys.get(1) {
            return Err(Error::at(
                ErrorKind::Semantic,
                defs[second].name.span,
                "a table can have only one PRIMARY KEY",
            ));
        }
        let mut primary: Vec<usize> = Vec::new();
        match (&create.primary_key, column_keys.first()) {
            (Some(_), Some(&position)) => {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    defs[position].name.span,
                    "PRIMARY KEY is declared both on a column and as a table constraint",
                ));
            }
            (Some(list), None) => {
                for ident in list {
                    let position = names
                        .iter()
                        .position(|name| *name == ident.name)
                        .ok_or_else(|| {
                            Error::at(
                                ErrorKind::UnknownColumn,
                                ident.span,
                                format!("column `{}` does not exist", ident.name),
                            )
                        })?;
                    if primary.contains(&position) {
                        return Err(Error::at(
                            ErrorKind::Semantic,
                            ident.span,
                            format!("column `{}` appears twice in PRIMARY KEY", ident.name),
                        ));
                    }
                    primary.push(position);
                }
            }
            (None, Some(&position)) => primary.push(position),
            (None, None) => {}
        }
        if primary.is_empty() {
            return Err(Error::at(
                ErrorKind::Semantic,
                create.table.name.span,
                format!("table `{}` has no PRIMARY KEY", create.table.name.name),
            ));
        }

        let mut columns = Vec::with_capacity(defs.len());
        for (position, def) in defs.iter().enumerate() {
            let data_type = data_type_of(def.type_name);
            let is_key = primary.contains(&position);
            if is_key {
                if !data_type.can_key() {
                    return Err(Error::at(
                        ErrorKind::Semantic,
                        def.type_span,
                        format!(
                            "column `{}` of type {} cannot be a PRIMARY KEY",
                            def.name.name,
                            type_name(data_type)
                        ),
                    ));
                }
                if def.not_null == Some(false) {
                    return Err(Error::at(
                        ErrorKind::Semantic,
                        def.span,
                        format!("PRIMARY KEY column `{}` cannot be nullable", def.name.name),
                    ));
                }
            }
            // Columns are nullable unless NOT NULL is given or they are part of the key.
            let nullable = !is_key && def.not_null != Some(true);
            let mut column = Column::new(def.name.name.clone(), data_type);
            if nullable {
                column = column.nullable();
            }
            if let Some(default) = &def.default {
                column = column.with_default(self.column_default(default, data_type, nullable)?);
            }
            columns.push(column);
        }

        TableDefinition::new(columns, primary)
            .map_err(|error| Error::at(ErrorKind::Semantic, create.span, error.to_string()))
    }

    /// Binds a `DEFAULT` expression. The grammar allows only a literal, optionally signed.
    fn column_default(
        &mut self,
        expr: &Expr,
        data_type: DataType,
        nullable: bool,
    ) -> Result<Value> {
        let constant = match &expr.kind {
            ExprKind::Literal(_) => true,
            ExprKind::Unary {
                op: UnaryOp::Neg | UnaryOp::Plus,
                operand,
            } => matches!(operand.kind, ExprKind::Literal(_)),
            _ => false,
        };
        if !constant {
            return Err(Error::at(
                ErrorKind::Semantic,
                expr.span,
                "DEFAULT must be a literal constant",
            ));
        }
        let pre = self.expr(expr, Scope::NONE)?;
        let bound = self.coerce(pre, data_type)?;
        match bound.kind {
            BoundExprKind::Literal(Value::Null) if !nullable => Err(Error::at(
                ErrorKind::Semantic,
                expr.span,
                "DEFAULT NULL is not allowed for a NOT NULL column",
            )),
            BoundExprKind::Literal(value) => Ok(value),
            _ => Err(Error::at(
                ErrorKind::Semantic,
                expr.span,
                "DEFAULT must be a literal constant",
            )),
        }
    }

    fn drop_table(&mut self, drop: &DropTable) -> Result<BoundDropTable> {
        let (schema, name) = self.qualified_name(&drop.table)?;
        let existed = match self.catalog.table(schema, name)? {
            Some(found) => {
                self.depend(&found);
                true
            }
            None if drop.if_exists => false,
            None => return Err(self.unknown_table(schema, name, drop.table.span)?),
        };
        Ok(BoundDropTable {
            schema: schema.to_owned(),
            name: name.to_owned(),
            if_exists: drop.if_exists,
            existed,
        })
    }

    fn create_index(&mut self, create: &CreateIndex) -> Result<BoundCreateIndex> {
        let table = self.resolve_table(&create.table)?;
        check_name(&create.name)?;
        if !create.if_not_exists
            && self
                .catalog
                .index_table(&table.schema, &create.name.name)?
                .is_some()
        {
            return Err(Error::at(
                ErrorKind::Semantic,
                create.name.span,
                format!("index `{}` already exists", create.name.name),
            ));
        }
        let mut columns = Vec::with_capacity(create.columns.len());
        for ident in &create.columns {
            let position = Self::table_column(&table, ident)?;
            if columns.contains(&position) {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    ident.span,
                    format!("column `{}` appears twice in the index", ident.name),
                ));
            }
            if matches!(
                table.columns[position].data_type,
                DataType::Float32 | DataType::Float64
            ) {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    ident.span,
                    format!(
                        "column `{}` is floating point and cannot be indexed",
                        ident.name
                    ),
                ));
            }
            columns.push(position);
        }
        let mut definition = IndexDefinition::new(columns);
        if create.unique {
            definition = definition.unique();
        }
        Ok(BoundCreateIndex {
            table,
            name: create.name.name.clone(),
            if_not_exists: create.if_not_exists,
            definition,
        })
    }

    fn drop_index(&mut self, drop: &DropIndex) -> Result<BoundDropIndex> {
        let (schema, name) = self.qualified_name(&drop.name)?;
        if !drop.if_exists && self.catalog.index_table(schema, name)?.is_none() {
            let message = if self.catalog.schema_exists(schema)? {
                format!("index `{name}` does not exist")
            } else {
                format!("schema `{schema}` does not exist")
            };
            return Err(Error::at(ErrorKind::UnknownTable, drop.name.span, message));
        }
        Ok(BoundDropIndex {
            schema: schema.to_owned(),
            name: name.to_owned(),
            if_exists: drop.if_exists,
        })
    }

    /// The value of one column in a row: converted to the column type, with NULL rejected for a
    /// `NOT NULL` column when the NULL is written literally.
    fn column_value(&mut self, pre: Pre, column: &super::BoundColumn) -> Result<BoundExpr> {
        if let Pre::Null { span } = pre
            && !column.nullable
        {
            return Err(Error::at(
                ErrorKind::Semantic,
                span,
                format!("column `{}` is NOT NULL", column.name),
            ));
        }
        self.coerce(pre, column.data_type)
    }

    fn insert(&mut self, insert: &Insert) -> Result<BoundInsert> {
        let table = self.resolve_table(&insert.table)?;
        let positions: Vec<usize> = match &insert.columns {
            None => (0..table.columns.len()).collect(),
            Some(list) => {
                let mut positions = Vec::with_capacity(list.len());
                for ident in list {
                    let position = Self::table_column(&table, ident)?;
                    if positions.contains(&position) {
                        return Err(Error::at(
                            ErrorKind::Semantic,
                            ident.span,
                            format!("column `{}` is listed twice", ident.name),
                        ));
                    }
                    positions.push(position);
                }
                positions
            }
        };

        let mut rows = Vec::with_capacity(insert.rows.len());
        for row in &insert.rows {
            let row_span = match (row.first(), row.last()) {
                (Some(first), Some(last)) => first.span.to(last.span),
                _ => insert.span,
            };
            if row.len() != positions.len() {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    row_span,
                    format!(
                        "expected {} values but found {}",
                        positions.len(),
                        row.len()
                    ),
                ));
            }
            let mut values: Vec<Option<BoundExpr>> = std::iter::repeat_with(|| None)
                .take(table.columns.len())
                .collect();
            for (&position, expr) in positions.iter().zip(row) {
                let pre = self.expr(expr, Scope::NONE)?;
                values[position] = Some(self.column_value(pre, &table.columns[position])?);
            }
            let mut bound = Vec::with_capacity(values.len());
            for (position, value) in values.into_iter().enumerate() {
                bound.push(match value {
                    Some(value) => value,
                    None => omitted_value(&table.columns[position], insert.table.span)?,
                });
            }
            rows.push(bound);
        }
        Ok(BoundInsert { table, rows })
    }

    fn select(&mut self, select: &Select) -> Result<BoundSelect> {
        // The parser refuses more; a statement built by hand is held to the same limit.
        if select.joins.len() >= crate::limits::MAX_JOINED_TABLES {
            return Err(Error::at(
                ErrorKind::LimitExceeded,
                select.span,
                "too many joined tables",
            ));
        }
        let table = self.resolve_table(&select.from)?;
        let mut joined = Vec::with_capacity(select.joins.len());
        for join in &select.joins {
            joined.push(self.resolve_table(&join.table)?);
        }
        // A join, or an alias, is bound through a multi-table scope; a plain single table keeps
        // the single-table one.
        let mut entries: Vec<ScopeTable<'_>> = Vec::new();
        if !select.joins.is_empty() || select.from_alias.is_some() {
            let first = ScopeTable {
                name: select
                    .from_alias
                    .as_ref()
                    .map_or(&*table.name, |alias| alias.name.as_str()),
                table: &table,
                offset: 0,
                padded: false,
            };
            let mut offset = table.columns.len();
            entries.push(first);
            for (join, bound) in select.joins.iter().zip(&joined) {
                let name = join
                    .alias
                    .as_ref()
                    .map_or(&*bound.name, |alias| alias.name.as_str());
                if entries.iter().any(|entry| entry.name == name) {
                    return Err(Error::at(
                        ErrorKind::Semantic,
                        join.alias
                            .as_ref()
                            .map_or(join.table.span, |alias| alias.span),
                        format!("table name `{name}` appears twice in FROM; give one an alias"),
                    ));
                }
                entries.push(ScopeTable {
                    name,
                    table: bound,
                    offset,
                    padded: join.kind == JoinKind::Left,
                });
                offset += bound.columns.len();
            }
        }
        let scope = Scope {
            table: Some(&table),
            tables: &entries,
        };
        // Each ON sees the tables joined so far. Aggregates are not allowed there.
        let mut conditions = Vec::with_capacity(select.joins.len());
        for (index, join) in select.joins.iter().enumerate() {
            let on = match &join.on {
                None => None,
                Some(expr) => {
                    let visible = Scope {
                        table: Some(&table),
                        tables: &entries[..index + 2],
                    };
                    let pre = self.expr(expr, visible)?;
                    Some(self.coerce(pre, DataType::Boolean)?)
                }
            };
            conditions.push(on);
        }
        // WHERE is bound first so that a parameter it types can be used in the select list.
        // Aggregates are not allowed in WHERE or GROUP BY.
        let filter = self.filter(select.filter.as_ref(), scope)?;
        let mut group_by = Vec::with_capacity(select.group_by.len());
        // A select-list item named again by number or alias adds nothing to the grouping, and
        // binding each repeat would copy the item once more: `GROUP BY 1, 1, ...` grew with
        // the square of the statement's length.
        let mut referenced: Vec<*const Expr> = Vec::new();
        for expr in &select.group_by {
            let found = group_reference(expr, &select.items, scope)?;
            if let Some(target) = found {
                if referenced.contains(&std::ptr::from_ref(target)) {
                    continue;
                }
                referenced.push(std::ptr::from_ref(target));
            }
            let target = found.unwrap_or(expr);
            let pre = self.expr(target, scope)?;
            group_by.push(self.default_pre(pre)?);
        }
        // The select list, HAVING and ORDER BY may call aggregates.
        self.aggregates = Some(Vec::new());
        let tail = self.select_tail(select, &table, scope);
        let aggregates = self.aggregates.take().unwrap_or_default();
        let (mut projection, having, mut order_by) = tail?;
        let grouped = !group_by.is_empty() || !aggregates.is_empty() || having.is_some();
        let having = if grouped {
            for column in &mut projection {
                let expr = std::mem::replace(&mut column.expr, placeholder());
                column.expr = group_space(expr, &group_by)?;
            }
            for key in &mut order_by {
                let expr = std::mem::replace(&mut key.expr, placeholder());
                key.expr = group_space(expr, &group_by)?;
            }
            having
                .map(|expr| group_space(expr, &group_by))
                .transpose()?
        } else {
            None
        };
        if select.distinct {
            // DISTINCT sorts its output, so each key must be an output column.
            for key in &mut order_by {
                let position = projection
                    .iter()
                    .position(|column| equivalent(&column.expr, &key.expr))
                    .ok_or_else(|| {
                        Error::at(
                            ErrorKind::Semantic,
                            key.expr.span,
                            "with SELECT DISTINCT, ORDER BY expressions must appear in the select list",
                        )
                    })?;
                key.expr.kind = BoundExprKind::Column(position);
            }
        }
        let limit = select
            .limit
            .as_ref()
            .map(|expr| self.row_count(expr))
            .transpose()?;
        let offset = select
            .offset
            .as_ref()
            .map(|expr| self.row_count(expr))
            .transpose()?;
        // The scope's borrows end here, so the tables move into the statement.
        let joins = select
            .joins
            .iter()
            .zip(joined)
            .zip(conditions)
            .map(|((join, table), on)| BoundJoin {
                kind: join.kind,
                table,
                on,
            })
            .collect();
        Ok(BoundSelect {
            table,
            joins,
            projection,
            filter,
            aggregation: grouped.then_some(BoundAggregation {
                group_by,
                aggregates,
            }),
            having,
            distinct: select.distinct,
            order_by,
            limit,
            offset,
        })
    }

    /// The select list, `HAVING` and `ORDER BY`, bound against the input row. Aggregate calls are
    /// still placeholders; [`select`](Self::select) rewrites them.
    fn select_tail(
        &mut self,
        select: &Select,
        table: &BoundTableRef,
        scope: Scope<'_>,
    ) -> Result<(Vec<BoundProjection>, Option<BoundExpr>, Vec<BoundOrder>)> {
        let mut projection = Vec::with_capacity(select.items.len());
        // The explicit alias of each output column, for ORDER BY. Collected only when there is
        // an ORDER BY, so a plain SELECT allocates nothing for it.
        let ordered = !select.order_by.is_empty();
        let mut aliases: Vec<Option<String>> = Vec::new();
        let single = [ScopeTable {
            name: &table.name,
            table,
            offset: 0,
            padded: false,
        }];
        let tables = if scope.tables.is_empty() {
            &single[..]
        } else {
            scope.tables
        };
        for item in &select.items {
            match item {
                SelectItem::Wildcard { span } => {
                    for entry in tables {
                        for (position, column) in entry.table.columns.iter().enumerate() {
                            if ordered {
                                aliases.push(None);
                            }
                            projection.push(BoundProjection {
                                name: column.name.clone(),
                                expr: BoundExpr {
                                    kind: BoundExprKind::Column(entry.offset + position),
                                    ty: SqlType::Known(column.data_type),
                                    nullable: column.nullable || entry.padded,
                                    span: *span,
                                },
                            });
                        }
                    }
                }
                SelectItem::Expr { expr, alias } => {
                    let pre = self.expr(expr, scope)?;
                    let bound = self.default_pre(pre)?;
                    let name = match (alias, &bound.kind) {
                        (Some(alias), _) => alias.name.clone(),
                        (None, BoundExprKind::Column(position)) => tables
                            .iter()
                            .rev()
                            .find(|entry| entry.offset <= *position)
                            .and_then(|entry| entry.table.columns.get(*position - entry.offset))
                            .map_or_else(String::new, |column| column.name.clone()),
                        (None, _) => String::new(),
                    };
                    if ordered {
                        aliases.push(alias.as_ref().map(|alias| alias.name.clone()));
                    }
                    projection.push(BoundProjection { name, expr: bound });
                }
            }
        }
        let having = match &select.having {
            None => None,
            Some(expr) => {
                let pre = self.expr(expr, scope)?;
                Some(self.coerce(pre, DataType::Boolean)?)
            }
        };
        let mut order_by = Vec::with_capacity(select.order_by.len());
        // A select-list item named again sorts nothing more: rows that tie on its first key tie
        // on every repeat. Each repeat would copy the item, so `ORDER BY 1, 1, ...` grew with
        // the square of the statement's length.
        let mut sorted = vec![false; projection.len()];
        for item in &select.order_by {
            let expr = match output_reference(&item.expr, &aliases, projection.len())? {
                Some(index) if std::mem::replace(&mut sorted[index], true) => continue,
                Some(index) => {
                    let mut expr = projection[index].expr.clone();
                    expr.span = item.expr.span;
                    expr
                }
                None => {
                    let pre = self.expr(&item.expr, scope)?;
                    self.default_pre(pre)?
                }
            };
            order_by.push(BoundOrder {
                expr,
                descending: item.descending,
                nulls_first: item.nulls_first.unwrap_or(!item.descending),
            });
        }
        Ok((projection, having, order_by))
    }

    /// `LIMIT` and `OFFSET` take a non-negative integer literal or a parameter, typed UInt64.
    fn row_count(&mut self, expr: &Expr) -> Result<BoundExpr> {
        let pre = self.expr(expr, Scope::NONE)?;
        match pre {
            Pre::Int { value, span } => {
                let count = u64::try_from(value).map_err(|_| {
                    Error::at(
                        ErrorKind::Semantic,
                        span,
                        "LIMIT and OFFSET must not be negative",
                    )
                })?;
                Ok(BoundExpr {
                    kind: BoundExprKind::Literal(Value::UInt64(count)),
                    ty: SqlType::Known(DataType::UInt64),
                    nullable: false,
                    span,
                })
            }
            pre @ Pre::Param { .. } => self.coerce(pre, DataType::UInt64),
            Pre::Done(bound) if matches!(bound.kind, BoundExprKind::Parameter(_)) => {
                self.coerce(Pre::Done(bound), DataType::UInt64)
            }
            other => Err(Error::at(
                ErrorKind::TypeMismatch,
                other.span(),
                "LIMIT and OFFSET take an integer literal or a parameter",
            )),
        }
    }

    /// A `WHERE` predicate: Boolean, or NULL.
    fn filter(&mut self, filter: Option<&Expr>, scope: Scope<'_>) -> Result<Option<BoundExpr>> {
        match filter {
            None => Ok(None),
            Some(expr) => {
                let pre = self.expr(expr, scope)?;
                Ok(Some(self.coerce(pre, DataType::Boolean)?))
            }
        }
    }

    fn update(&mut self, update: &Update) -> Result<BoundUpdate> {
        let table = self.resolve_table(&update.table)?;
        let scope = Scope {
            table: Some(&table),
            ..Scope::NONE
        };
        let mut assignments: Vec<BoundAssignment> = Vec::with_capacity(update.assignments.len());
        for assignment in &update.assignments {
            let position = Self::table_column(&table, &assignment.column)?;
            if assignments.iter().any(|done| done.position == position) {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    assignment.column.span,
                    format!("column `{}` is assigned twice", assignment.column.name),
                ));
            }
            let pre = self.expr(&assignment.value, scope)?;
            let value = self.column_value(pre, &table.columns[position])?;
            assignments.push(BoundAssignment { position, value });
        }
        let filter = self.filter(update.filter.as_ref(), scope)?;
        Ok(BoundUpdate {
            table,
            assignments,
            filter,
        })
    }

    fn delete(&mut self, delete: &Delete) -> Result<BoundDelete> {
        let table = self.resolve_table(&delete.table)?;
        let filter = self.filter(
            delete.filter.as_ref(),
            Scope {
                table: Some(&table),
                ..Scope::NONE
            },
        )?;
        Ok(BoundDelete { table, filter })
    }
}

/// The value of a column that an `INSERT` does not list: its default, else NULL if nullable.
/// A stand-in while an expression is moved out to be rewritten.
fn placeholder() -> BoundExpr {
    BoundExpr {
        kind: BoundExprKind::Literal(Value::Null),
        ty: SqlType::Null,
        nullable: true,
        span: Span::default(),
    }
}

/// The select item a `GROUP BY` expression names, if it names one: a 1-based item number, or an
/// unqualified name equal to an item's alias that is not also a column in `scope` (a column of
/// the input wins, as in SQLite). The item is then grouped by as if written there. A select list
/// with `*` has no item numbers.
fn group_reference<'s>(
    expr: &Expr,
    items: &'s [SelectItem],
    scope: Scope<'_>,
) -> Result<Option<&'s Expr>> {
    let item_expr = |item: &'s SelectItem| match item {
        SelectItem::Expr { expr, .. } => Some(expr),
        _ => None,
    };
    match &expr.kind {
        ExprKind::Literal(Literal::Integer(number)) => {
            let found = usize::try_from(*number)
                .ok()
                .filter(|&number| number >= 1)
                .and_then(|number| items.get(number - 1))
                .filter(|_| items.iter().all(|item| item_expr(item).is_some()))
                .and_then(item_expr);
            match found {
                Some(target) => Ok(Some(target)),
                None => Err(Error::at(
                    ErrorKind::Semantic,
                    expr.span,
                    format!("GROUP BY column {number} is not an item of the select list"),
                )),
            }
        }
        ExprKind::Column {
            table: None,
            column,
        } if !scope.has_column(&column.name) => Ok(items.iter().find_map(|item| match item {
            SelectItem::Expr {
                expr,
                alias: Some(alias),
            } if alias.name == column.name => Some(expr),
            _ => None,
        })),
        _ => Ok(None),
    }
}

/// The output column an `ORDER BY` expression names, if it names one: a 1-based column number,
/// or an unqualified name equal to an explicit alias. Any other expression is evaluated against
/// the input row. A name that is both an alias and a table column means the alias, as in SQLite.
/// A negative integer literal is a column number too, and never a valid one, as in SQLite.
fn output_reference(
    expr: &Expr,
    aliases: &[Option<String>],
    outputs: usize,
) -> Result<Option<usize>> {
    match &expr.kind {
        ExprKind::Unary {
            op: UnaryOp::Neg,
            operand,
        } if matches!(operand.kind, ExprKind::Literal(Literal::Integer(_))) => Err(Error::at(
            ErrorKind::Semantic,
            expr.span,
            format!("ORDER BY column numbers run from 1 to {outputs}"),
        )),
        ExprKind::Literal(Literal::Integer(number)) => {
            let index = usize::try_from(*number)
                .ok()
                .filter(|&number| (1..=outputs).contains(&number))
                .ok_or_else(|| {
                    Error::at(
                        ErrorKind::Semantic,
                        expr.span,
                        format!(
                            "ORDER BY column {number} is not in the select list (1 to {outputs})"
                        ),
                    )
                })?;
            Ok(Some(index - 1))
        }
        ExprKind::Column {
            table: None,
            column,
        } => Ok(aliases
            .iter()
            .position(|alias| alias.as_deref() == Some(column.name.as_str()))),
        _ => Ok(None),
    }
}

fn omitted_value(column: &super::BoundColumn, span: Span) -> Result<BoundExpr> {
    let value = match (&column.default, column.nullable) {
        (Some(default), _) => default.clone(),
        (None, true) => Value::Null,
        (None, false) => {
            return Err(Error::at(
                ErrorKind::Semantic,
                span,
                format!(
                    "column `{}` is NOT NULL, has no DEFAULT, and is not listed",
                    column.name
                ),
            ));
        }
    };
    Ok(BoundExpr {
        nullable: matches!(value, Value::Null),
        kind: BoundExprKind::Literal(value),
        ty: SqlType::Known(column.data_type),
        span,
    })
}

/// The column of a column-level constraint, found by its span, or `None` for a table-level one.
fn column_level_check(create: &CreateTable, span: Span) -> Option<&Ident> {
    create
        .columns
        .iter()
        .find(|column| column.span.start <= span.start && span.end <= column.span.end)
        .map(|column| &column.name)
}

/// The constraint names of one table so far, and for each generated base name the next number
/// to try, so that naming each constraint takes constant time.
#[derive(Default)]
struct ConstraintNames {
    taken: std::collections::HashSet<String>,
    next: std::collections::HashMap<String, usize>,
}

/// The constraint's own name, or a generated `table[_cols]_suffix` not used yet in this table.
fn constraint_name(
    explicit: Option<String>,
    table: &str,
    columns: &[Ident],
    suffix: &str,
    span: Span,
    names: &mut ConstraintNames,
) -> Result<String> {
    let name = match explicit {
        Some(name) => name,
        None => {
            let mut base = table.to_owned();
            for column in columns {
                base.push('_');
                base.push_str(&column.name);
            }
            base.push('_');
            base.push_str(suffix);
            // The first of `base`, `base1`, `base2`, ... not taken. Numbers below the one
            // remembered for `base` are all taken already, and names are never released.
            let mut candidate = base.clone();
            if names.taken.contains(&candidate) {
                let n = names.next.entry(base.clone()).or_insert(1);
                loop {
                    candidate = format!("{base}{n}");
                    *n += 1;
                    if !names.taken.contains(&candidate) {
                        break;
                    }
                }
            }
            if candidate.len() > 63 {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    span,
                    format!(
                        "generated constraint name `{candidate}` is longer than 63 bytes; \
                         name the constraint with CONSTRAINT name"
                    ),
                ));
            }
            candidate
        }
    };
    if names.taken.contains(&name) {
        return Err(Error::at(
            ErrorKind::Semantic,
            span,
            format!("constraint `{name}` is declared twice"),
        ));
    }
    names.taken.insert(name.clone());
    Ok(name)
}

/// Lowers a bound CHECK expression to the engine's stored form.
fn lower_check(expr: &BoundExpr) -> Result<CheckExpr> {
    let lower = |inner: &BoundExpr| lower_check(inner).map(Box::new);
    Ok(match &expr.kind {
        BoundExprKind::Literal(value) => CheckExpr::Literal(value.clone()),
        BoundExprKind::Column(position) => CheckExpr::Column(*position),
        BoundExprKind::Not(operand) => CheckExpr::Not(lower(operand)?),
        BoundExprKind::Negate(operand) => CheckExpr::Negate(lower(operand)?),
        BoundExprKind::Widen(operand) => match expr.ty {
            SqlType::Known(target) => CheckExpr::Widen(target, lower(operand)?),
            SqlType::Null => {
                return Err(Error::at(
                    ErrorKind::Semantic,
                    expr.span,
                    "internal error: widening without a type",
                ));
            }
        },
        BoundExprKind::IsNull { operand, negated } => CheckExpr::IsNull(*negated, lower(operand)?),
        BoundExprKind::Aggregate(_) | BoundExprKind::OuterColumn(_) => {
            return Err(Error::at(
                ErrorKind::Semantic,
                expr.span,
                "aggregate functions are not allowed in CHECK",
            ));
        }
        BoundExprKind::Binary { op, left, right } => {
            let op = match op {
                BinaryOp::Or => CheckOp::Or,
                BinaryOp::And => CheckOp::And,
                BinaryOp::Eq => CheckOp::Eq,
                BinaryOp::NotEq => CheckOp::NotEq,
                BinaryOp::Lt => CheckOp::Lt,
                BinaryOp::LtEq => CheckOp::LtEq,
                BinaryOp::Gt => CheckOp::Gt,
                BinaryOp::GtEq => CheckOp::GtEq,
                BinaryOp::Concat => CheckOp::Concat,
                BinaryOp::Add => CheckOp::Add,
                BinaryOp::Sub => CheckOp::Sub,
                BinaryOp::Mul => CheckOp::Mul,
                BinaryOp::Div => CheckOp::Div,
                BinaryOp::Rem => CheckOp::Rem,
            };
            CheckExpr::Binary(op, lower(left)?, lower(right)?)
        }
        BoundExprKind::Parameter(_) => {
            return Err(Error::at(
                ErrorKind::Semantic,
                expr.span,
                "parameters are not allowed in a CHECK constraint",
            ));
        }
    })
}
