// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Parser for PinSQL statements, following `docs/SQL_GRAMMAR.md`.
//!
//! This module owns the token cursor and the statement grammar. Expressions are parsed by a Pratt
//! parser in [`expr`]. The parser works on the complete token vector from [`tokenize`]. Every loop
//! either consumes a token or stops. Expression nesting lives on an explicit stack bounded by
//! `Limits::max_expression_depth`, and statements nest only one level, so malformed input yields an
//! error rather than a panic, an endless loop or a stack overflow.

mod expr;
#[cfg(test)]
mod tests;

use std::fmt::Display;

use crate::ast::{
    Assignment, ColumnDef, ConstraintKind, CreateIndex, CreateTable, Delete, DropIndex, DropTable,
    ExplainMode, Expr, ExprKind, ForeignKeyClause, Ident, Insert, Join, JoinKind, Literal,
    OrderItem, ParsedStatement, ReferentialAction, Select, SelectItem, Statement, TableConstraint,
    TableName, TypeName, Update,
};
use crate::lexer::{Keyword, Token, TokenKind, identifier_text, tokenize};
use crate::{Error, ErrorKind, Limits, Result, Span};

/// Parses exactly one statement, optionally followed by one `;`, then end of input.
pub fn parse(sql: &str, limits: &Limits) -> Result<ParsedStatement> {
    let _scope = pincore::profile::scope(pincore::profile::Phase::SqlParse);
    let mut parser = Parser::new(sql, limits)?;
    let parsed = parser.parsed_statement()?;
    parser.eat(TokenKind::Semicolon);
    if parser.at_end() {
        Ok(parsed)
    } else {
        Err(parser.unexpected("end of input"))
    }
}

/// Parses a `;`-separated script. Empty statements (repeated or leading `;`) are skipped. Parameter
/// numbering restarts for each statement.
pub fn parse_script(sql: &str, limits: &Limits) -> Result<Vec<ParsedStatement>> {
    let mut parser = Parser::new(sql, limits)?;
    let mut statements = Vec::new();
    loop {
        while parser.eat(TokenKind::Semicolon) {}
        if parser.at_end() {
            break;
        }
        statements.push(parser.parsed_statement()?);
        if parser.at_end() {
            break;
        }
        if !parser.eat(TokenKind::Semicolon) {
            return Err(parser.unexpected("`;` or end of input"));
        }
    }
    Ok(statements)
}

/// The cursor over the tokens of one source text.
struct Parser<'a> {
    source: &'a str,
    tokens: Vec<Token>,
    pos: usize,
    /// Span of the most recently consumed token.
    last: Span,
    /// The empty span at the end of the source, used for end-of-input errors.
    eof: Span,
    limits: Limits,
    params: Params,
}

/// Parameter bookkeeping for the statement being parsed.
#[derive(Default)]
struct Params {
    style: Option<ParamStyle>,
    /// Number of `?` placeholders seen so far.
    positional: usize,
    /// Largest `$N` seen so far.
    numbered: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ParamStyle {
    Positional,
    Numbered,
}

/// One item of a `CREATE TABLE` body before the key rules are checked.
enum TableElement {
    Column(ColumnDef, Vec<TableConstraint>),
    PrimaryKey { columns: Vec<Ident>, span: Span },
    Constraint(TableConstraint),
}

impl<'a> Parser<'a> {
    fn new(source: &'a str, limits: &Limits) -> Result<Self> {
        // The lexer rejects sources longer than `u32::MAX`, so the end offset fits in a span.
        let tokens = tokenize(source, limits)?;
        let end = source.len() as u32;
        Ok(Self {
            source,
            tokens,
            pos: 0,
            last: Span::default(),
            eof: Span::new(end, end),
            limits: *limits,
            params: Params::default(),
        })
    }

    /// Parses one statement and records its parameter count. Parameter state is per statement.
    fn parsed_statement(&mut self) -> Result<ParsedStatement> {
        self.params = Params::default();
        let statement = self.statement()?;
        let count = match self.params.style {
            Some(ParamStyle::Positional) => self.params.positional,
            Some(ParamStyle::Numbered) => self.params.numbered as usize,
            None => 0,
        };
        let parameter_count = u32::try_from(count).map_err(|_| {
            Error::new(
                ErrorKind::LimitExceeded,
                "too many parameters in one statement",
            )
        })?;
        Ok(ParsedStatement {
            statement,
            parameter_count,
        })
    }

    /// `EXPLAIN [COSTS | ANALYZE] statement`. The cursor is on `EXPLAIN`, a contextual word: it
    /// is only special at the start of a statement, as are `COSTS` and `ANALYZE` right after it.
    /// Only DML can be explained, and `EXPLAIN ANALYZE` runs only a `SELECT`.
    fn explain(&mut self) -> Result<Statement> {
        let start = self.advance();
        let mut mode = ExplainMode::Plan;
        if let Some(token) = self.peek() {
            if self.is_word(token, "costs") {
                mode = ExplainMode::Costs;
            } else if self.is_word(token, "analyze") {
                mode = ExplainMode::Analyze;
            }
            if mode != ExplainMode::Plan {
                self.advance();
            }
        }
        let token = self
            .peek()
            .ok_or_else(|| self.unexpected("a statement to explain"))?;
        if mode == ExplainMode::Analyze
            && matches!(
                token.kind,
                TokenKind::Keyword(Keyword::Insert | Keyword::Update | Keyword::Delete)
            )
        {
            return Err(unsupported_at(
                token.span,
                format!("EXPLAIN ANALYZE of {}", self.describe(token)),
            ));
        }
        let explainable = matches!(
            token.kind,
            TokenKind::Keyword(
                Keyword::Select | Keyword::Insert | Keyword::Update | Keyword::Delete
            )
        );
        if !explainable {
            let what = if self.is_word(token, "explain")
                || self.is_word(token, "analyze")
                || self.is_word(token, "costs")
            {
                "nested EXPLAIN".to_owned()
            } else {
                format!("EXPLAIN of {}", self.describe(token))
            };
            return Err(unsupported_at(token.span, what));
        }
        let statement = self.statement()?;
        Ok(Statement::Explain {
            statement: Box::new(statement),
            mode,
            span: self.span_from(start),
        })
    }

    /// `ANALYZE [ [schema '.'] table ]`. The cursor is on `ANALYZE`, a contextual word.
    fn analyze(&mut self) -> Result<Statement> {
        let start = self.advance();
        let table = if self.at_end() || self.peek_kind() == Some(TokenKind::Semicolon) {
            None
        } else {
            Some(self.table_name()?)
        };
        Ok(Statement::Analyze {
            table,
            span: self.span_from(start),
        })
    }

    fn statement(&mut self) -> Result<Statement> {
        let token = self.peek().ok_or_else(|| self.unexpected("a statement"))?;
        if self.is_word(token, "with") {
            return Err(unsupported_at(token.span, "WITH"));
        }
        if self.is_word(token, "explain") {
            return self.explain();
        }
        if self.is_word(token, "analyze") {
            return self.analyze();
        }
        let TokenKind::Keyword(keyword) = token.kind else {
            return Err(self.found_error(token, "a statement"));
        };
        match keyword {
            Keyword::Create => {
                let start = self.advance();
                if self.eat_kw(Keyword::Unique) {
                    self.expect_word("index")?;
                    return self.create_index(start, true);
                }
                if self.eat_word("index") {
                    return self.create_index(start, false);
                }
                self.check_unsupported_object(start, "CREATE")?;
                self.expect_kw(Keyword::Table)?;
                self.create_table(start)
            }
            Keyword::Drop => {
                let start = self.advance();
                if self.eat_word("index") {
                    return self.drop_index(start);
                }
                self.check_unsupported_object(start, "DROP")?;
                self.expect_kw(Keyword::Table)?;
                self.drop_table(start)
            }
            Keyword::Insert => {
                let start = self.advance();
                self.expect_kw(Keyword::Into)?;
                self.insert(start)
            }
            Keyword::Select => {
                let start = self.advance();
                self.select(start)
            }
            Keyword::Update => {
                let start = self.advance();
                self.update(start)
            }
            Keyword::Delete => {
                let start = self.advance();
                self.expect_kw(Keyword::From)?;
                self.delete(start)
            }
            Keyword::Begin => {
                let start = self.advance();
                self.optional_work();
                Ok(Statement::Begin {
                    span: self.span_from(start),
                })
            }
            Keyword::Commit => {
                let start = self.advance();
                self.optional_work();
                Ok(Statement::Commit {
                    span: self.span_from(start),
                })
            }
            Keyword::Rollback => {
                let start = self.advance();
                self.rollback(start)
            }
            Keyword::Savepoint => {
                let start = self.advance();
                let name = self.ident()?;
                Ok(Statement::Savepoint {
                    name,
                    span: self.span_from(start),
                })
            }
            Keyword::Release => {
                let start = self.advance();
                self.eat_kw(Keyword::Savepoint);
                let name = self.ident()?;
                Ok(Statement::Release {
                    name,
                    span: self.span_from(start),
                })
            }
            Keyword::Alter => Err(unsupported_at(token.span, "ALTER TABLE")),
            _ => Err(self.found_error(token, "a statement")),
        }
    }

    /// `CREATE VIEW` and `DROP VIEW` are recognized but unsupported.
    fn check_unsupported_object(&self, verb: Span, verb_name: &str) -> Result<()> {
        let Some(token) = self.peek() else {
            return Ok(());
        };
        let object =
            if token.kind == TokenKind::Keyword(Keyword::Unique) || self.is_word(token, "index") {
                "INDEX"
            } else if self.is_word(token, "view") {
                "VIEW"
            } else {
                return Ok(());
            };
        Err(unsupported_at(
            verb.to(token.span),
            format!("{verb_name} {object}"),
        ))
    }

    /// `CREATE TABLE` after the `TABLE` keyword.
    fn create_table(&mut self, start: Span) -> Result<Statement> {
        let if_not_exists = if self.eat_kw(Keyword::If) {
            self.expect_kw(Keyword::Not)?;
            self.expect_kw(Keyword::Exists)?;
            true
        } else {
            false
        };
        let table = self.table_name()?;
        self.expect(TokenKind::LParen, "`(`")?;
        let max = self.limits.max_list_items;
        let elements = self.comma_list(max, "table elements", |p| p.table_element())?;
        self.expect(TokenKind::RParen, "`)`")?;
        let (columns, primary_key, constraints) = assemble_table(&table, elements)?;
        Ok(Statement::CreateTable(CreateTable {
            if_not_exists,
            table,
            columns,
            primary_key,
            constraints,
            span: self.span_from(start),
        }))
    }

    fn table_element(&mut self) -> Result<TableElement> {
        // CONSTRAINT, CHECK and FOREIGN are contextual words: a column may be named after
        // them, and is then followed by a type keyword rather than what a constraint needs.
        let named = self.is_word_at(0, "constraint")
            && matches!(
                self.peek_nth_kind(1),
                Some(TokenKind::Identifier | TokenKind::QuotedIdentifier)
            );
        if named
            || self.is_kw(Keyword::Unique)
            || (self.is_word_at(0, "check") && self.peek_nth_kind(1) == Some(TokenKind::LParen))
            || (self.is_word_at(0, "foreign")
                && self.peek_nth_kind(1) == Some(TokenKind::Keyword(Keyword::Key)))
        {
            let start = self.current_span();
            let name = if named {
                self.advance();
                Some(self.ident()?)
            } else {
                None
            };
            if self.is_kw(Keyword::Primary) {
                return Err(unsupported_at(
                    self.current_span(),
                    "naming a PRIMARY KEY constraint",
                ));
            }
            let kind = if self.eat_kw(Keyword::Unique) {
                ConstraintKind::Unique(self.column_list("UNIQUE columns")?)
            } else if self.eat_word("check") {
                ConstraintKind::Check(self.check_body()?)
            } else if self.eat_word("foreign") {
                self.expect_kw(Keyword::Key)?;
                let columns = self.column_list("foreign key columns")?;
                ConstraintKind::ForeignKey(self.references(columns)?)
            } else {
                return Err(self.unexpected("UNIQUE, CHECK or FOREIGN KEY"));
            };
            return Ok(TableElement::Constraint(TableConstraint {
                name,
                kind,
                span: self.span_from(start),
            }));
        }
        if self.is_kw(Keyword::Primary) {
            let start = self.advance();
            self.expect_kw(Keyword::Key)?;
            self.expect(TokenKind::LParen, "`(`")?;
            let max = self.limits.max_list_items;
            let columns = self.comma_list(max, "key columns", |p| p.ident())?;
            self.expect(TokenKind::RParen, "`)`")?;
            return Ok(TableElement::PrimaryKey {
                columns,
                span: self.span_from(start),
            });
        }
        let (column, constraints) = self.column_def()?;
        Ok(TableElement::Column(column, constraints))
    }

    /// `'(' ident { ',' ident } ')'`.
    fn column_list(&mut self, what: &str) -> Result<Vec<Ident>> {
        self.expect(TokenKind::LParen, "`(`")?;
        let max = self.limits.max_list_items;
        let columns = self.comma_list(max, what, |p| p.ident())?;
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(columns)
    }

    /// `'(' expr ')'` after `CHECK`.
    fn check_body(&mut self) -> Result<Expr> {
        self.expect(TokenKind::LParen, "`(`")?;
        let expr = self.expr()?;
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(expr)
    }

    /// `REFERENCES table [(columns)] { ON DELETE action | ON UPDATE action }`, with the
    /// cursor on `REFERENCES`. Unsupported actions and options are rejected, never ignored.
    fn references(&mut self, columns: Vec<Ident>) -> Result<ForeignKeyClause> {
        self.expect_word("references")?;
        let parent = self.table_name()?;
        let parent_columns = if self.peek_kind() == Some(TokenKind::LParen) {
            Some(self.column_list("referenced columns")?)
        } else {
            None
        };
        let mut on_delete = None;
        let mut on_update = None;
        loop {
            let at = self.current_span();
            if self.is_word_at(0, "match") {
                self.advance();
                if !self.eat_word("simple") {
                    return Err(unsupported_at(self.current_span(), "MATCH FULL or PARTIAL"));
                }
                continue;
            }
            if self.is_word_at(0, "deferrable")
                || self.is_word_at(0, "initially")
                || (self.is_kw(Keyword::Not) && self.is_word_at(1, "deferrable"))
            {
                return Err(unsupported_at(at, "deferred constraint checking"));
            }
            if !self.eat_kw(Keyword::On) {
                break;
            }
            let slot = if self.eat_kw(Keyword::Delete) {
                &mut on_delete
            } else if self.eat_kw(Keyword::Update) {
                &mut on_update
            } else {
                return Err(self.unexpected("DELETE or UPDATE"));
            };
            let action_at = self.current_span();
            let action = if self.eat_word("restrict") {
                ReferentialAction::Restrict
            } else if self.eat_word("no") {
                self.expect_word("action")?;
                ReferentialAction::NoAction
            } else if self.eat_word("cascade") {
                return Err(unsupported_at(action_at, "ON DELETE/UPDATE CASCADE"));
            } else if self.eat_kw(Keyword::Set) {
                return Err(unsupported_at(
                    action_at.to(self.current_span()),
                    "SET NULL and SET DEFAULT referential actions",
                ));
            } else {
                return Err(self.unexpected("NO ACTION or RESTRICT"));
            };
            if slot.replace(action).is_some() {
                return Err(duplicate_at(at, self.last, "referential action"));
            }
        }
        Ok(ForeignKeyClause {
            columns,
            parent,
            parent_columns,
            on_delete: on_delete.unwrap_or_default(),
            on_update: on_update.unwrap_or_default(),
        })
    }

    /// Whether the token `n` places ahead is the unquoted word `word`.
    fn is_word_at(&self, n: usize, word: &str) -> bool {
        self.tokens
            .get(self.pos + n)
            .is_some_and(|&token| self.is_word(token, word))
    }

    fn column_def(&mut self) -> Result<(ColumnDef, Vec<TableConstraint>)> {
        let name = self.ident()?;
        let (type_name, type_span) = self.type_name()?;
        let mut not_null = None;
        let mut primary_key = false;
        let mut default = None;
        let mut constraints = Vec::new();
        loop {
            let at = self.current_span();
            let named = self.is_word_at(0, "constraint");
            if named
                || self.is_kw(Keyword::Unique)
                || (self.is_word_at(0, "check") && self.peek_nth_kind(1) == Some(TokenKind::LParen))
                || self.is_word_at(0, "references")
            {
                let constraint_name = if named {
                    self.advance();
                    Some(self.ident()?)
                } else {
                    None
                };
                let column = || vec![name.clone()];
                let kind = if self.eat_kw(Keyword::Unique) {
                    ConstraintKind::Unique(column())
                } else if self.is_word_at(0, "check")
                    && self.peek_nth_kind(1) == Some(TokenKind::LParen)
                {
                    self.advance();
                    ConstraintKind::Check(self.check_body()?)
                } else if self.is_word_at(0, "references") {
                    ConstraintKind::ForeignKey(self.references(column())?)
                } else if matches!(
                    self.peek_kind(),
                    Some(TokenKind::Keyword(
                        Keyword::Primary | Keyword::Not | Keyword::Null | Keyword::Default
                    ))
                ) {
                    return Err(unsupported_at(
                        self.current_span(),
                        "naming a PRIMARY KEY, NULL, NOT NULL or DEFAULT constraint",
                    ));
                } else {
                    return Err(self.unexpected("UNIQUE, CHECK or REFERENCES"));
                };
                constraints.push(TableConstraint {
                    name: constraint_name,
                    kind,
                    span: self.span_from(at),
                });
                continue;
            }
            match self.peek_kind() {
                Some(TokenKind::Keyword(Keyword::Not)) => {
                    self.advance();
                    self.expect_kw(Keyword::Null)?;
                    if not_null.is_some() {
                        return Err(duplicate_at(at, self.last, "NULL or NOT NULL"));
                    }
                    not_null = Some(true);
                }
                Some(TokenKind::Keyword(Keyword::Null)) => {
                    self.advance();
                    if not_null.is_some() {
                        return Err(duplicate_at(at, self.last, "NULL or NOT NULL"));
                    }
                    not_null = Some(false);
                }
                Some(TokenKind::Keyword(Keyword::Primary)) => {
                    self.advance();
                    self.expect_kw(Keyword::Key)?;
                    if primary_key {
                        return Err(duplicate_at(at, self.last, "PRIMARY KEY"));
                    }
                    primary_key = true;
                }
                Some(TokenKind::Keyword(Keyword::Default)) => {
                    self.advance();
                    if default.is_some() {
                        return Err(duplicate_at(at, self.last, "DEFAULT"));
                    }
                    default = Some(self.literal_expr()?);
                }
                _ => break,
            }
        }
        Ok((
            ColumnDef {
                span: name.span.to(self.last),
                name,
                type_name,
                type_span,
                not_null,
                primary_key,
                default,
            },
            constraints,
        ))
    }

    /// A type name. `DECIMAL` and `NUMERIC` are unsupported, and `VARCHAR(n)` is rejected
    /// because length limits are not enforced yet.
    fn type_name(&mut self) -> Result<(TypeName, Span)> {
        let token = self.peek().ok_or_else(|| self.unexpected("a type name"))?;
        let name = match token.kind {
            TokenKind::Keyword(keyword) => match keyword {
                Keyword::Boolean => TypeName::Boolean,
                Keyword::TinyInt => TypeName::TinyInt,
                Keyword::SmallInt => TypeName::SmallInt,
                Keyword::Int | Keyword::Integer => TypeName::Integer,
                Keyword::BigInt => TypeName::BigInt,
                Keyword::UBigInt => TypeName::UBigInt,
                Keyword::Real | Keyword::Float => TypeName::Real,
                Keyword::Double => TypeName::Double,
                Keyword::Text | Keyword::Varchar => TypeName::Text,
                Keyword::Blob | Keyword::Bytea => TypeName::Blob,
                _ => return Err(self.unexpected("a type name")),
            },
            TokenKind::Identifier
                if self.is_word(token, "decimal") || self.is_word(token, "numeric") =>
            {
                let word = self.name_of(token).to_ascii_uppercase();
                return Err(unsupported_at(token.span, word));
            }
            _ => return Err(self.unexpected("a type name")),
        };
        self.advance();
        let mut span = token.span;
        match token.kind {
            TokenKind::Keyword(Keyword::Double) if self.is_kw(Keyword::Precision) => {
                span = span.to(self.advance());
            }
            TokenKind::Keyword(Keyword::Varchar) if self.peek_kind() == Some(TokenKind::LParen) => {
                self.advance();
                if !matches!(self.peek_kind(), Some(TokenKind::Integer(_))) {
                    return Err(self.unexpected("a length"));
                }
                self.advance();
                self.expect(TokenKind::RParen, "`)`")?;
                return Err(unsupported_at(
                    token.span.to(self.last),
                    "VARCHAR(n) length limits",
                ));
            }
            _ => {}
        }
        Ok((name, span))
    }

    fn drop_table(&mut self, start: Span) -> Result<Statement> {
        let if_exists = if self.eat_kw(Keyword::If) {
            self.expect_kw(Keyword::Exists)?;
            true
        } else {
            false
        };
        let table = self.table_name()?;
        Ok(Statement::DropTable(DropTable {
            if_exists,
            table,
            span: self.span_from(start),
        }))
    }

    /// `CREATE [UNIQUE] INDEX` after the `INDEX` word.
    fn create_index(&mut self, start: Span, unique: bool) -> Result<Statement> {
        let if_not_exists = if self.eat_kw(Keyword::If) {
            self.expect_kw(Keyword::Not)?;
            self.expect_kw(Keyword::Exists)?;
            true
        } else {
            false
        };
        if let Some(token) = self.peek()
            && token.kind == TokenKind::Keyword(Keyword::On)
        {
            return Err(self.found_error(token, "an index name"));
        }
        let name = self.ident()?;
        self.expect_kw(Keyword::On)?;
        let table = self.table_name()?;
        self.expect(TokenKind::LParen, "`(`")?;
        let max = self.limits.max_list_items;
        let columns = self.comma_list(max, "index columns", |p| {
            let column = p.ident()?;
            if p.peek_kind() == Some(TokenKind::Keyword(Keyword::Desc)) {
                return Err(unsupported_at(p.current_span(), "DESC index columns"));
            }
            p.eat_kw(Keyword::Asc);
            Ok(column)
        })?;
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(Statement::CreateIndex(CreateIndex {
            unique,
            if_not_exists,
            name,
            table,
            columns,
            span: self.span_from(start),
        }))
    }

    /// `DROP INDEX` after the `INDEX` word.
    fn drop_index(&mut self, start: Span) -> Result<Statement> {
        let if_exists = if self.eat_kw(Keyword::If) {
            self.expect_kw(Keyword::Exists)?;
            true
        } else {
            false
        };
        let name = self.table_name()?;
        Ok(Statement::DropIndex(DropIndex {
            if_exists,
            name,
            span: self.span_from(start),
        }))
    }

    fn insert(&mut self, start: Span) -> Result<Statement> {
        let table = self.table_name()?;
        let columns = if self.eat(TokenKind::LParen) {
            let max = self.limits.max_list_items;
            let columns = self.comma_list(max, "columns", |p| p.ident())?;
            self.expect(TokenKind::RParen, "`)`")?;
            Some(columns)
        } else {
            None
        };
        if self.is_kw(Keyword::Select) {
            return Err(unsupported_at(self.current_span(), "INSERT ... SELECT"));
        }
        self.expect_kw(Keyword::Values)?;
        let max_rows = self.limits.max_insert_rows;
        let rows = self.comma_list(max_rows, "rows", |p| p.row())?;
        Ok(Statement::Insert(Insert {
            table,
            columns,
            rows,
            span: self.span_from(start),
        }))
    }

    /// One `( expr, ... )` row of `VALUES`.
    fn row(&mut self) -> Result<Vec<Expr>> {
        self.expect(TokenKind::LParen, "`(`")?;
        let max = self.limits.max_list_items;
        let values = self.comma_list(max, "values", |p| p.expr())?;
        self.expect(TokenKind::RParen, "`)`")?;
        Ok(values)
    }

    fn select(&mut self, start: Span) -> Result<Statement> {
        let distinct = self.eat_kw(Keyword::Distinct);
        if !distinct {
            self.eat_kw(Keyword::All);
        }
        let items = if self.peek_kind() == Some(TokenKind::Star) {
            let span = self.advance();
            vec![SelectItem::Wildcard { span }]
        } else {
            let max = self.limits.max_list_items;
            self.comma_list(max, "select items", |p| p.select_item())?
        };
        self.expect_kw(Keyword::From)?;
        let from = self.table_name()?;
        let from_alias = self.table_alias()?;
        let mut joins = Vec::new();
        while let Some(join) = self.join()? {
            // The FROM table counts as one.
            if joins.len() + 1 >= crate::limits::MAX_JOINED_TABLES {
                return Err(Error::at(
                    ErrorKind::LimitExceeded,
                    join.span,
                    "too many joined tables",
                ));
            }
            joins.push(join);
        }
        if self.peek_kind() == Some(TokenKind::Comma) {
            return Err(unsupported_at(self.current_span(), "a comma join"));
        }
        let filter = self.optional_where()?;
        let mut group_by = Vec::new();
        if self.eat_kw(Keyword::Group) {
            self.expect_kw(Keyword::By)?;
            let max = self.limits.max_list_items;
            group_by = self.comma_list(max, "GROUP BY items", |p| p.expr())?;
        }
        let having = if self.eat_kw(Keyword::Having) {
            Some(self.expr()?)
        } else {
            None
        };
        let order_by = self.optional_order_by()?;
        let mut limit = None;
        let mut offset = None;
        if self.eat_kw(Keyword::Limit) {
            limit = Some(self.limit_expr()?);
            if self.eat_kw(Keyword::Offset) {
                offset = Some(self.limit_expr()?);
            }
        }
        Ok(Statement::Select(Box::new(Select {
            distinct,
            items,
            from,
            from_alias,
            joins,
            filter,
            group_by,
            having,
            order_by,
            limit,
            offset,
            span: self.span_from(start),
        })))
    }

    /// `[AS] alias` after a table name. A bare word that begins a clause PinSQL recognizes
    /// (`LEFT`, `INNER`, `CROSS`, ...) is not an alias.
    fn table_alias(&mut self) -> Result<Option<Ident>> {
        if self.eat_kw(Keyword::As) || self.is_bare_alias() {
            return Ok(Some(self.ident()?));
        }
        Ok(None)
    }

    /// One join clause, if one starts here. `RIGHT`, `FULL`, `NATURAL` and `USING` are
    /// unsupported.
    fn join(&mut self) -> Result<Option<Join>> {
        let start = self.current_span();
        let kind = if self.eat_kw(Keyword::Join) {
            Some((JoinKind::Inner, true))
        } else if self.is_word_at(0, "inner") {
            self.advance();
            self.expect_kw(Keyword::Join)?;
            Some((JoinKind::Inner, true))
        } else if self.is_word_at(0, "left") {
            self.advance();
            self.eat_word("outer");
            self.expect_kw(Keyword::Join)?;
            Some((JoinKind::Left, true))
        } else if self.is_word_at(0, "cross") {
            self.advance();
            self.expect_kw(Keyword::Join)?;
            Some((JoinKind::Inner, false))
        } else {
            None
        };
        let Some((kind, needs_on)) = kind else {
            return Ok(None);
        };
        let table = self.table_name()?;
        let alias = self.table_alias()?;
        let on = if needs_on {
            if self.is_word_at(0, "using") {
                return Err(unsupported_at(self.current_span(), "USING"));
            }
            self.expect_kw(Keyword::On)?;
            Some(self.expr()?)
        } else {
            None
        };
        Ok(Some(Join {
            kind,
            table,
            alias,
            on,
            span: self.span_from(start),
        }))
    }

    /// `[ORDER BY item, ...]`.
    fn optional_order_by(&mut self) -> Result<Vec<OrderItem>> {
        if self.peek_kind() != Some(TokenKind::Keyword(Keyword::Order)) {
            return Ok(Vec::new());
        }
        self.advance();
        self.expect_kw(Keyword::By)?;
        let max = self.limits.max_list_items;
        self.comma_list(max, "ORDER BY items", |p| p.order_item())
    }

    /// `expr [ASC | DESC] [NULLS FIRST | NULLS LAST]`.
    fn order_item(&mut self) -> Result<OrderItem> {
        let expr = self.expr()?;
        let start = expr.span;
        let descending = if self.eat_kw(Keyword::Desc) {
            true
        } else {
            self.eat_kw(Keyword::Asc);
            false
        };
        let nulls_first = if self.eat_word("nulls") {
            if self.eat_word("first") {
                Some(true)
            } else if self.eat_word("last") {
                Some(false)
            } else {
                return Err(self.unexpected("FIRST or LAST"));
            }
        } else {
            None
        };
        Ok(OrderItem {
            expr,
            descending,
            nulls_first,
            span: self.span_from(start),
        })
    }

    fn select_item(&mut self) -> Result<SelectItem> {
        let expr = self.expr()?;
        let alias = if self.eat_kw(Keyword::As) || self.is_bare_alias() {
            Some(self.ident()?)
        } else {
            None
        };
        Ok(SelectItem::Expr { expr, alias })
    }

    /// Whether the next token can be an alias without `AS`. Words that begin an unsupported
    /// clause are not aliases, so they are reported as unsupported.
    fn is_bare_alias(&self) -> bool {
        match self.peek() {
            Some(token) => match token.kind {
                TokenKind::QuotedIdentifier => true,
                TokenKind::Identifier => self.unsupported_construct(token).is_none(),
                _ => false,
            },
            None => false,
        }
    }

    /// `LIMIT` and `OFFSET` take an integer literal or a parameter.
    fn limit_expr(&mut self) -> Result<Expr> {
        let expr = self.expr()?;
        if matches!(
            expr.kind,
            ExprKind::Literal(Literal::Integer(_)) | ExprKind::Parameter(_)
        ) {
            Ok(expr)
        } else {
            Err(syntax_at(
                expr.span,
                "LIMIT and OFFSET take an integer literal or a parameter",
            ))
        }
    }

    fn update(&mut self, start: Span) -> Result<Statement> {
        let table = self.table_name()?;
        self.expect_kw(Keyword::Set)?;
        let max = self.limits.max_list_items;
        let assignments = self.comma_list(max, "assignments", |p| p.assignment())?;
        let filter = self.optional_where()?;
        Ok(Statement::Update(Update {
            table,
            assignments,
            filter,
            span: self.span_from(start),
        }))
    }

    fn assignment(&mut self) -> Result<Assignment> {
        let column = self.ident()?;
        self.expect(TokenKind::Eq, "`=`")?;
        let value = self.expr()?;
        Ok(Assignment {
            span: column.span.to(value.span),
            column,
            value,
        })
    }

    fn delete(&mut self, start: Span) -> Result<Statement> {
        let table = self.table_name()?;
        let filter = self.optional_where()?;
        Ok(Statement::Delete(Delete {
            table,
            filter,
            span: self.span_from(start),
        }))
    }

    fn rollback(&mut self, start: Span) -> Result<Statement> {
        self.optional_work();
        let savepoint = if self.eat_kw(Keyword::To) {
            self.eat_kw(Keyword::Savepoint);
            Some(self.ident()?)
        } else {
            None
        };
        Ok(Statement::Rollback {
            savepoint,
            span: self.span_from(start),
        })
    }

    /// The optional `TRANSACTION` or `WORK` after `BEGIN`, `COMMIT` and `ROLLBACK`.
    fn optional_work(&mut self) {
        if !self.eat_kw(Keyword::Transaction) {
            self.eat_kw(Keyword::Work);
        }
    }

    fn optional_where(&mut self) -> Result<Option<Expr>> {
        if self.eat_kw(Keyword::Where) {
            Ok(Some(self.expr()?))
        } else {
            Ok(None)
        }
    }

    /// `[schema '.'] table`.
    fn table_name(&mut self) -> Result<TableName> {
        if self.peek_kind() == Some(TokenKind::LParen)
            && self.peek_nth_kind(1) == Some(TokenKind::Keyword(Keyword::Select))
        {
            return Err(unsupported_at(
                self.current_span(),
                "a subquery in place of a table",
            ));
        }
        let first = self.ident()?;
        if self.eat(TokenKind::Dot) {
            let name = self.ident()?;
            Ok(TableName {
                span: first.span.to(name.span),
                schema: Some(first),
                name,
            })
        } else {
            Ok(TableName {
                span: first.span,
                schema: None,
                name: first,
            })
        }
    }

    /// An identifier or quoted identifier. Reserved words are not identifiers.
    fn ident(&mut self) -> Result<Ident> {
        match self.peek() {
            Some(token)
                if matches!(
                    token.kind,
                    TokenKind::Identifier | TokenKind::QuotedIdentifier
                ) =>
            {
                let name = self.name_of(token);
                self.advance();
                Ok(Ident {
                    name,
                    span: token.span,
                })
            }
            _ => Err(self.unexpected("an identifier")),
        }
    }

    /// The name of an identifier token: folded for unquoted names, unescaped for quoted ones.
    fn name_of(&self, token: Token) -> String {
        identifier_text(self.source, &token).into_owned()
    }

    /// Whether `token` is an unquoted identifier spelled `word`, ignoring ASCII case.
    fn is_word(&self, token: Token, word: &str) -> bool {
        token.kind == TokenKind::Identifier && identifier_text(self.source, &token) == word
    }

    /// Consumes an unquoted identifier spelled `word` if it is next.
    fn eat_word(&mut self, word: &str) -> bool {
        match self.peek() {
            Some(token) if self.is_word(token, word) => {
                self.advance();
                true
            }
            _ => false,
        }
    }

    fn expect_word(&mut self, word: &str) -> Result<()> {
        if self.eat_word(word) {
            Ok(())
        } else {
            Err(self.unexpected(&format!("`{}`", word.to_ascii_uppercase())))
        }
    }

    /// A comma-separated list with at least one item. Fails with a limit error before the item
    /// that would exceed `limit`. Each item consumes at least one token or fails, so the loop
    /// always makes progress.
    fn comma_list<T>(
        &mut self,
        limit: usize,
        what: &str,
        mut item: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let mut items = Vec::new();
        loop {
            if items.len() >= limit {
                return Err(Error::at(
                    ErrorKind::LimitExceeded,
                    self.current_span(),
                    format!("more than {limit} {what} in one list"),
                ));
            }
            items.push(item(self)?);
            if !self.eat(TokenKind::Comma) {
                return Ok(items);
            }
        }
    }

    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn peek_kind(&self) -> Option<TokenKind> {
        self.peek().map(|token| token.kind)
    }

    fn peek_nth_kind(&self, n: usize) -> Option<TokenKind> {
        self.tokens.get(self.pos + n).map(|token| token.kind)
    }

    fn at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    /// The span of the next token, or the empty span at the end of the source.
    fn current_span(&self) -> Span {
        self.peek().map_or(self.eof, |token| token.span)
    }

    /// Consumes the next token and returns its span. Callers check the token first. At end of
    /// input this consumes nothing and returns the end span.
    fn advance(&mut self) -> Span {
        match self.tokens.get(self.pos).copied() {
            Some(token) => {
                self.pos += 1;
                self.last = token.span;
                token.span
            }
            None => self.eof,
        }
    }

    /// The span from `start` to the end of the last consumed token.
    fn span_from(&self, start: Span) -> Span {
        start.to(self.last)
    }

    fn is_kw(&self, keyword: Keyword) -> bool {
        self.peek_kind() == Some(TokenKind::Keyword(keyword))
    }

    fn eat(&mut self, kind: TokenKind) -> bool {
        if self.peek_kind() == Some(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn eat_kw(&mut self, keyword: Keyword) -> bool {
        self.eat(TokenKind::Keyword(keyword))
    }

    fn expect(&mut self, kind: TokenKind, expected: &str) -> Result<Span> {
        if self.peek_kind() == Some(kind) {
            Ok(self.advance())
        } else {
            Err(self.unexpected(expected))
        }
    }

    fn expect_kw(&mut self, keyword: Keyword) -> Result<Span> {
        self.expect(TokenKind::Keyword(keyword), keyword.as_str())
    }

    /// An "expected X, found Y" error at the next token. If that token begins a construct PinSQL
    /// recognizes but does not support, the error is an unsupported error naming it instead.
    fn unexpected(&self, expected: &str) -> Error {
        match self.peek() {
            Some(token) => match self.unsupported_construct(token) {
                Some(construct) => unsupported_at(token.span, construct),
                None => self.found_error(token, expected),
            },
            None => syntax_at(self.eof, format!("expected {expected}, found end of input")),
        }
    }

    /// A plain syntax error at `token`, without the unsupported check.
    fn found_error(&self, token: Token, expected: &str) -> Error {
        syntax_at(
            token.span,
            format!("expected {expected}, found {}", self.describe(token)),
        )
    }

    /// Names the construct a token begins when PinSQL recognizes it but does not support.
    fn unsupported_construct(&self, token: Token) -> Option<&'static str> {
        match token.kind {
            TokenKind::Keyword(keyword) => match keyword {
                Keyword::Add => Some("ADD"),
                Keyword::All => Some("ALL"),
                Keyword::Alter => Some("ALTER TABLE"),
                Keyword::Asc | Keyword::Desc | Keyword::Order => Some("ORDER BY"),
                Keyword::Between => Some("BETWEEN"),
                Keyword::Cast => Some("CAST"),
                Keyword::Column => Some("COLUMN"),
                Keyword::Distinct => Some("DISTINCT"),
                Keyword::Exists => Some("EXISTS"),
                Keyword::Group => Some("GROUP BY"),
                Keyword::Having => Some("HAVING"),
                Keyword::In => Some("IN"),
                Keyword::Join => Some("JOIN"),
                Keyword::Like => Some("LIKE"),
                Keyword::On => Some("ON"),
                Keyword::Unique => Some("UNIQUE"),
                _ => None,
            },
            TokenKind::Identifier => match identifier_text(self.source, &token).as_ref() {
                "with" => Some("WITH"),
                "union" => Some("UNION"),
                "intersect" => Some("INTERSECT"),
                "except" => Some("EXCEPT"),
                "left" | "right" | "inner" | "outer" | "cross" | "natural" | "full" => Some("JOIN"),
                "using" => Some("USING"),
                "returning" => Some("RETURNING"),
                "check" => Some("CHECK"),
                "constraint" => Some("CONSTRAINT"),
                "references" => Some("REFERENCES"),
                "foreign" => Some("FOREIGN KEY"),
                "collate" => Some("COLLATE"),
                "case" => Some("CASE"),
                _ => None,
            },
            _ => None,
        }
    }

    /// A short description of a token for "found Y" messages.
    fn describe(&self, token: Token) -> String {
        match token.kind {
            TokenKind::Keyword(keyword) => format!("keyword {}", keyword.as_str()),
            TokenKind::Identifier => format!("identifier `{}`", self.preview(token)),
            TokenKind::QuotedIdentifier => format!("quoted identifier {}", self.preview(token)),
            TokenKind::String => "string literal".to_owned(),
            TokenKind::Blob => "blob literal".to_owned(),
            TokenKind::Integer(_) => "integer literal".to_owned(),
            TokenKind::Decimal => "decimal literal".to_owned(),
            TokenKind::Parameter(_) => "parameter".to_owned(),
            kind => format!("`{}`", symbol(kind)),
        }
    }

    /// The source text of a token, cut to a fixed length so error messages stay short.
    fn preview(&self, token: Token) -> String {
        const MAX_CHARS: usize = 64;
        let text = token.span.slice(self.source).unwrap_or("");
        if text.chars().count() > MAX_CHARS {
            let head: String = text.chars().take(MAX_CHARS).collect();
            format!("{head}...")
        } else {
            text.to_owned()
        }
    }
}

/// Checks the key rules of `CREATE TABLE` and splits the elements into columns and the optional
/// table-level key. A table needs exactly one key, given either per column or at table level.
type TableParts = (Vec<ColumnDef>, Option<Vec<Ident>>, Vec<TableConstraint>);

fn assemble_table(table: &TableName, elements: Vec<TableElement>) -> Result<TableParts> {
    let mut columns = Vec::new();
    let mut constraints = Vec::new();
    let mut column_key: Option<Span> = None;
    let mut table_key: Option<(Vec<Ident>, Span)> = None;
    for element in elements {
        match element {
            TableElement::Constraint(constraint) => constraints.push(constraint),
            TableElement::Column(column, column_constraints) => {
                constraints.extend(column_constraints);
                if column.primary_key {
                    if column_key.is_some() {
                        return Err(Error::at(
                            ErrorKind::Semantic,
                            column.span,
                            "a table can have only one column-level PRIMARY KEY; use PRIMARY KEY (...) for several columns",
                        ));
                    }
                    column_key = Some(column.span);
                }
                columns.push(column);
            }
            TableElement::PrimaryKey {
                columns: keys,
                span,
            } => {
                if table_key.is_some() {
                    return Err(Error::at(
                        ErrorKind::Semantic,
                        span,
                        "a table can have only one table-level PRIMARY KEY",
                    ));
                }
                table_key = Some((keys, span));
            }
        }
    }
    match (column_key, table_key) {
        (None, None) => Err(Error::at(
            ErrorKind::Semantic,
            table.span,
            format!("table `{}` has no PRIMARY KEY", table.name.name),
        )),
        (Some(_), Some((_, span))) => Err(Error::at(
            ErrorKind::Semantic,
            span,
            "PRIMARY KEY is declared both on a column and at table level",
        )),
        (_, key) => Ok((columns, key.map(|(keys, _)| keys), constraints)),
    }
}

fn syntax_at(span: Span, message: impl Into<String>) -> Error {
    Error::at(ErrorKind::Syntax, span, message)
}

fn unsupported_at(span: Span, construct: impl Display) -> Error {
    Error::at(
        ErrorKind::Unsupported,
        span,
        format!("{construct} is not supported yet"),
    )
}

fn duplicate_at(start: Span, end: Span, what: &str) -> Error {
    syntax_at(
        start.to(end),
        format!("duplicate {what} clause for this column"),
    )
}

/// The source text of a punctuation or operator token, for "found" messages.
fn symbol(kind: TokenKind) -> &'static str {
    match kind {
        TokenKind::Eq => "=",
        TokenKind::NotEq => "<>",
        TokenKind::Lt => "<",
        TokenKind::LtEq => "<=",
        TokenKind::Gt => ">",
        TokenKind::GtEq => ">=",
        TokenKind::Plus => "+",
        TokenKind::Minus => "-",
        TokenKind::Star => "*",
        TokenKind::Slash => "/",
        TokenKind::Percent => "%",
        TokenKind::Concat => "||",
        TokenKind::LParen => "(",
        TokenKind::RParen => ")",
        TokenKind::Comma => ",",
        TokenKind::Semicolon => ";",
        TokenKind::Dot => ".",
        _ => "token",
    }
}
