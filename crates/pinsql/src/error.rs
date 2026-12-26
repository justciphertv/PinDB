// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::fmt;

use crate::Span;

/// The category of a PinSQL error. Stable for programmatic handling.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// A character that cannot start any token.
    InvalidCharacter,
    /// A string literal or quoted identifier without its closing quote.
    UnterminatedString,
    /// A block comment without its closing `*/`.
    UnterminatedComment,
    /// A numeric, blob or parameter literal that is malformed or out of range.
    MalformedLiteral,
    /// Input that does not match the grammar.
    Syntax,
    /// Syntax PinSQL recognizes but does not support yet.
    Unsupported,
    /// A configured resource limit was exceeded.
    LimitExceeded,
    /// Input bytes are not valid UTF-8.
    InvalidUtf8,
    /// A table or schema name that does not resolve in the snapshot.
    UnknownTable,
    /// A column name that does not resolve in its table.
    UnknownColumn,
    /// An expression whose operand types are incompatible.
    TypeMismatch,
    /// Arithmetic or a conversion that does not fit the target type.
    NumericOverflow,
    /// Division or remainder by zero.
    DivisionByZero,
    /// Wrong number of parameter values, or a value of the wrong type.
    Parameter,
    /// A prepared statement's schema changed so that it no longer binds to the same parameter
    /// types or result columns. The statement must be prepared again.
    SchemaChanged,
    /// Any other semantic error (duplicate assignment, bad key definition, ...).
    Semantic,
    /// A transaction-control statement used in the wrong state.
    Transaction,
    /// An error from the relational engine.
    Engine,
    /// The statement was stopped through its session's [`CancelToken`](crate::CancelToken).
    Cancelled,
}

/// A PinSQL error with an optional source span.
#[derive(Debug)]
pub struct Error {
    kind: ErrorKind,
    message: String,
    span: Option<Span>,
    source: Option<pincore::relational::Error>,
}

impl Error {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            span: None,
            source: None,
        }
    }

    pub fn at(kind: ErrorKind, span: Span, message: impl Into<String>) -> Self {
        Self::new(kind, message).with_span(span)
    }

    pub fn with_span(mut self, span: Span) -> Self {
        self.span = Some(span);
        self
    }

    pub fn kind(&self) -> ErrorKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn span(&self) -> Option<Span> {
        self.span
    }

    /// The relational engine error, for `ErrorKind::Engine`.
    pub fn engine_error(&self) -> Option<&pincore::relational::Error> {
        self.source.as_ref()
    }
}

impl From<pincore::relational::Error> for Error {
    fn from(error: pincore::relational::Error) -> Self {
        let kind = match error {
            pincore::relational::Error::DivisionByZero => ErrorKind::DivisionByZero,
            pincore::relational::Error::Cancelled => ErrorKind::Cancelled,
            _ => ErrorKind::Engine,
        };
        Self {
            kind,
            message: error.to_string(),
            span: None,
            source: Some(error),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.span {
            Some(span) => write!(f, "{} at bytes {}..{}", self.message, span.start, span.end),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_ref()
            .map(|e| e as &(dyn std::error::Error + 'static))
    }
}

pub type Result<T> = std::result::Result<T, Error>;
