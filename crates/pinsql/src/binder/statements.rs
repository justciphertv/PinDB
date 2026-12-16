// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Statement binding: DDL, DML and transaction pass-through.

use pincore::relational::{Column, DataType, IndexDefinition, TableDefinition, Value};

use super::Binder;
use super::DEFAULT_SCHEMA;
use super::check_name;
use super::expr::{Pre, Scope, type_name};
use super::types::{
    BoundAssignment, BoundCreateIndex, BoundCreateTable, BoundDelete, BoundDropIndex,
    BoundDropTable, BoundExpr, BoundExprKind, BoundInsert, BoundProjection, BoundSelect,
    BoundStatementKind, BoundTableRef, BoundUpdate, SqlType,
};
use crate::ast::{
    CreateIndex, CreateTable, Delete, DropIndex, DropTable, Expr, ExprKind, Ident, Insert, Select,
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
            Statement::Explain { statement, .. } => {
                BoundStatementKind::Explain(Box::new(self.statement(statement)?))
            }
        })
    }

    /// Validates the schema and table names and applies the `public` default.
    fn qualified_name(&self, table: &TableName) -> Result<(String, String)> {
        let schema = match &table.schema {
            Some(schema) => {
                check_name(schema)?;
                schema.name.clone()
            }
            None => DEFAULT_SCHEMA.to_owned(),
        };
        check_name(&table.name)?;
        Ok((schema, table.name.name.clone()))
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
        match self.catalog.table(&schema, &name)? {
            Some(found) => {
                self.depend(&found);
                Ok(found)
            }
            None => Err(self.unknown_table(&schema, &name, table.span)?),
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
        if !self.catalog.schema_exists(&schema)? {
            return Err(Error::at(
                ErrorKind::UnknownTable,
                create.table.span,
                format!("schema `{schema}` does not exist"),
            ));
        }
        let mut already_exists = false;
        if let Some(existing) = self.catalog.table(&schema, &name)? {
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
        Ok(BoundCreateTable {
            schema,
            name,
            if_not_exists: create.if_not_exists,
            already_exists,
            definition,
        })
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
        let pre = self.expr(expr, Scope { table: None })?;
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
        let existed = match self.catalog.table(&schema, &name)? {
            Some(found) => {
                self.depend(&found);
                true
            }
            None if drop.if_exists => false,
            None => return Err(self.unknown_table(&schema, &name, drop.table.span)?),
        };
        Ok(BoundDropTable {
            schema,
            name,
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
        if !drop.if_exists && self.catalog.index_table(&schema, &name)?.is_none() {
            let message = if self.catalog.schema_exists(&schema)? {
                format!("index `{name}` does not exist")
            } else {
                format!("schema `{schema}` does not exist")
            };
            return Err(Error::at(ErrorKind::UnknownTable, drop.name.span, message));
        }
        Ok(BoundDropIndex {
            schema,
            name,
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
                let pre = self.expr(expr, Scope { table: None })?;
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
        let table = self.resolve_table(&select.from)?;
        let scope = Scope {
            table: Some(&table),
        };
        // WHERE is bound first so that a parameter it types can be used in the select list.
        let filter = self.filter(select.filter.as_ref(), scope)?;
        let mut projection = Vec::with_capacity(select.items.len());
        for item in &select.items {
            match item {
                SelectItem::Wildcard { span } => {
                    for (position, column) in table.columns.iter().enumerate() {
                        projection.push(BoundProjection {
                            name: column.name.clone(),
                            expr: BoundExpr {
                                kind: BoundExprKind::Column(position),
                                ty: SqlType::Known(column.data_type),
                                nullable: column.nullable,
                                span: *span,
                            },
                        });
                    }
                }
                SelectItem::Expr { expr, alias } => {
                    let pre = self.expr(expr, scope)?;
                    let bound = self.default_pre(pre)?;
                    let name = match (alias, &bound.kind) {
                        (Some(alias), _) => alias.name.clone(),
                        (None, BoundExprKind::Column(position)) => {
                            table.columns[*position].name.clone()
                        }
                        (None, _) => String::new(),
                    };
                    projection.push(BoundProjection { name, expr: bound });
                }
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
        Ok(BoundSelect {
            table,
            projection,
            filter,
            limit,
            offset,
        })
    }

    /// `LIMIT` and `OFFSET` take a non-negative integer literal or a parameter, typed UInt64.
    fn row_count(&mut self, expr: &Expr) -> Result<BoundExpr> {
        let pre = self.expr(expr, Scope { table: None })?;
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
            },
        )?;
        Ok(BoundDelete { table, filter })
    }
}

/// The value of a column that an `INSERT` does not list: its default, else NULL if nullable.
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
