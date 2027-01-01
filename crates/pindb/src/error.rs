// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{fmt, io, sync::Arc};

use pincore::{
    database::DatabaseError, file_pages::FilePageError, relational, wal_file::WalFileError,
    wal_tree::WalTreeError,
};
use pinsql::Span;

/// The result of a PinDB call.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// What kind of failure an [`Error`] is, and so what the caller can do about it.
///
/// The kinds follow section 15.2 of `docs/pindb.md`. More kinds may be added.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum ErrorKind {
    /// The SQL text does not parse. Fix the SQL.
    Syntax,
    /// The SQL parses but PinDB does not support it yet.
    Unsupported,
    /// The SQL names a table or column that does not exist, or is otherwise invalid.
    Semantic,
    /// The wrong number of parameters, or a parameter of the wrong type.
    Bind,
    /// A value of the wrong type, an arithmetic overflow, or a division by zero.
    Type,
    /// A primary key, unique, check, foreign-key or NOT NULL constraint refused the change.
    Constraint,
    /// Another transaction wrote the same data first. Retry the transaction.
    Conflict,
    /// The database is busy: another process holds its files, or a queue is full. Retry later.
    Busy,
    /// A prepared statement no longer matches the schema. Prepare it again.
    SchemaChanged,
    /// A configured limit was reached (transaction size, row size, result size, file size).
    LimitExceeded,
    /// The statement was cancelled. It left no changes.
    Cancelled,
    /// The API was used in a way it does not allow, such as a nested transaction.
    Misuse,
    /// Something asked for does not exist: no row for `query_one`, or no database file.
    NotFound,
    /// The files are damaged. Stop and keep a copy of them.
    Corruption,
    /// The files were written by a newer PinDB, or are not a PinDB database.
    UnsupportedFormat,
    /// The files need recovery that this open will not do on its own (see the message).
    RecoveryRequired,
    /// An operating-system I/O error.
    Io,
    /// The disk or quota is full.
    DiskFull,
    /// A commit may or may not have become durable. Reopen and check; do not retry blindly.
    CommitUnknown,
    /// A bug in PinDB. Please report it.
    Internal,
}

impl ErrorKind {
    /// Whether retrying the same work later can succeed: [`Conflict`](Self::Conflict) and
    /// [`Busy`](Self::Busy).
    pub fn is_retryable(self) -> bool {
        matches!(self, Self::Conflict | Self::Busy)
    }
}

/// A PinDB error: its [`ErrorKind`], a message, and for SQL errors the byte span they refer to.
///
/// One pointer wide, so a `Result` costs little on the success path.
#[derive(Debug)]
pub struct Error(Box<Inner>);

#[derive(Debug)]
struct Inner {
    kind: ErrorKind,
    message: String,
    span: Option<Span>,
    source: Option<Source>,
}

#[derive(Debug)]
enum Source {
    Sql(pinsql::Error),
    Relational(relational::Error),
    Tree(Arc<WalTreeError>),
    Io(io::Error),
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self(Box::new(Inner {
            kind,
            message: message.into(),
            span: None,
            source: None,
        }))
    }

    /// What kind of failure this is.
    pub fn kind(&self) -> ErrorKind {
        self.0.kind
    }

    /// The message, without the span.
    pub fn message(&self) -> &str {
        &self.0.message
    }

    /// For an error in SQL text, the byte range of the text it refers to.
    pub fn span(&self) -> Option<std::ops::Range<usize>> {
        self.0
            .span
            .map(|span| span.start as usize..span.end as usize)
    }

    /// Whether retrying the same work later can succeed; see [`ErrorKind::is_retryable`].
    pub fn is_retryable(&self) -> bool {
        self.0.kind.is_retryable()
    }

    pub(crate) fn with_message(mut self, message: impl Into<String>) -> Self {
        self.0.message = message.into();
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.span {
            Some(span) => write!(
                f,
                "{} at bytes {}..{}",
                self.0.message, span.start, span.end
            ),
            None => f.write_str(&self.0.message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self.0.source.as_ref()? {
            Source::Sql(error) => Some(error),
            Source::Relational(error) => Some(error),
            Source::Tree(error) => Some(&**error),
            Source::Io(error) => Some(error),
        }
    }
}

impl From<pinsql::Error> for Error {
    fn from(error: pinsql::Error) -> Self {
        use pinsql::ErrorKind as Sql;
        let kind = match error.kind() {
            Sql::InvalidCharacter
            | Sql::UnterminatedString
            | Sql::UnterminatedComment
            | Sql::MalformedLiteral
            | Sql::Syntax
            | Sql::InvalidUtf8 => ErrorKind::Syntax,
            Sql::Unsupported => ErrorKind::Unsupported,
            Sql::LimitExceeded => ErrorKind::LimitExceeded,
            Sql::UnknownTable | Sql::UnknownColumn | Sql::Semantic => ErrorKind::Semantic,
            Sql::TypeMismatch | Sql::NumericOverflow | Sql::DivisionByZero => ErrorKind::Type,
            Sql::Parameter => ErrorKind::Bind,
            Sql::SchemaChanged => ErrorKind::SchemaChanged,
            Sql::Transaction => ErrorKind::Misuse,
            Sql::Cancelled => ErrorKind::Cancelled,
            Sql::Engine => error
                .engine_error()
                .map_or(ErrorKind::Internal, relational_kind),
            _ => ErrorKind::Internal,
        };
        let message = match error.engine_error() {
            Some(engine) => engine_message(engine),
            None => error.message().to_owned(),
        };
        Self(Box::new(Inner {
            kind,
            message,
            span: error.span(),
            source: Some(Source::Sql(error)),
        }))
    }
}

/// Added to a storage limit error, which otherwise names no cause.
const STORAGE_LIMIT_HINT: &str = "the changes of one transaction must fit in one commit (about 8 MiB of \
pages), and the file in max_size_bytes; split the transaction or raise max_size_bytes";

fn engine_message(error: &relational::Error) -> String {
    match error {
        relational::Error::Storage(_) if relational_kind(error) == ErrorKind::LimitExceeded => {
            format!("{error}: {STORAGE_LIMIT_HINT}")
        }
        _ => error.to_string(),
    }
}

impl From<relational::Error> for Error {
    fn from(error: relational::Error) -> Self {
        Self(Box::new(Inner {
            kind: relational_kind(&error),
            message: engine_message(&error),
            span: None,
            source: Some(Source::Relational(error)),
        }))
    }
}

impl From<DatabaseError> for Error {
    fn from(error: DatabaseError) -> Self {
        relational::Error::Storage(error).into()
    }
}

impl From<WalTreeError> for Error {
    fn from(error: WalTreeError) -> Self {
        Self(Box::new(Inner {
            kind: tree_kind(&error),
            message: error.to_string(),
            span: None,
            source: Some(Source::Tree(Arc::new(error))),
        }))
    }
}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self(Box::new(Inner {
            kind: io_kind(&error),
            message: error.to_string(),
            span: None,
            source: Some(Source::Io(error)),
        }))
    }
}

fn relational_kind(error: &relational::Error) -> ErrorKind {
    use relational::Error as E;
    match error {
        E::Storage(error) => database_kind(error),
        E::TypeMismatch | E::IntegerOverflow | E::DivisionByZero | E::FieldCount => ErrorKind::Type,
        E::NullRequired
        | E::DuplicateKey
        | E::AlreadyExists
        | E::UniqueViolation(_)
        | E::CheckViolation(_)
        | E::ForeignKeyViolation(_) => ErrorKind::Constraint,
        E::InvalidName | E::InvalidDefinition(_) | E::NotFound | E::ColumnOutOfRange => {
            ErrorKind::Semantic
        }
        E::KeyTooLarge
        | E::RowTooLarge
        | E::CatalogTooLarge
        | E::LimitExceeded
        | E::IdExhausted => ErrorKind::LimitExceeded,
        E::Corrupt(_) => ErrorKind::Corruption,
        E::UnsupportedFormat(_) | E::RawDatabase => ErrorKind::UnsupportedFormat,
        E::Cancelled => ErrorKind::Cancelled,
        E::IndexLeftBuilding { .. } => ErrorKind::RecoveryRequired,
        _ => ErrorKind::Internal,
    }
}

fn database_kind(error: &DatabaseError) -> ErrorKind {
    use DatabaseError as E;
    match error {
        E::Storage(error) => tree_kind(error),
        E::Conflict => ErrorKind::Conflict,
        E::HistoryFull | E::SnapshotBusy | E::QueueFull | E::InUse => ErrorKind::Busy,
        E::TransactionLimit | E::WriteLimit => ErrorKind::LimitExceeded,
        E::Closed => ErrorKind::Misuse,
        E::OutcomeUnknown(_) => ErrorKind::CommitUnknown,
        E::InvalidCommitWindow | E::InvalidCheckpointPolicy | E::InvalidAnchorLag => {
            ErrorKind::Misuse
        }
        _ => ErrorKind::Internal,
    }
}

fn tree_kind(error: &WalTreeError) -> ErrorKind {
    use WalTreeError as E;
    match error {
        E::Page(error) | E::Journal(error) => page_kind(error),
        E::Wal(error) => wal_kind(error),
        E::BoundaryUpdateFailed { .. } => ErrorKind::CommitUnknown,
        E::RecoveryRequired { .. } => ErrorKind::RecoveryRequired,
        _ => ErrorKind::Internal,
    }
}

fn page_kind(error: &FilePageError) -> ErrorKind {
    match error {
        FilePageError::Io(error) => io_kind(error),
        FilePageError::Storage(error) => storage_kind(error),
        FilePageError::Busy => ErrorKind::Busy,
        FilePageError::NeedsReopen => ErrorKind::RecoveryRequired,
        _ => ErrorKind::Internal,
    }
}

fn wal_kind(error: &WalFileError) -> ErrorKind {
    match error {
        WalFileError::Io(error) => io_kind(error),
        WalFileError::Format(error) => storage_kind(error),
        WalFileError::Busy => ErrorKind::Busy,
        WalFileError::IncompleteTail { .. } | WalFileError::NeedsReopen => {
            ErrorKind::RecoveryRequired
        }
        WalFileError::CommitUnknown(_) => ErrorKind::CommitUnknown,
        _ => ErrorKind::Internal,
    }
}

fn storage_kind(error: &pindb_types::Error) -> ErrorKind {
    use pindb_types::Error as E;
    match error {
        E::Corruption(_) | E::PageNotFound(_) | E::StalePage(_) | E::SlotOutOfRange(_) => {
            ErrorKind::Corruption
        }
        E::UnsupportedFormat(_) => ErrorKind::UnsupportedFormat,
        E::LimitExceeded | E::PageFull => ErrorKind::LimitExceeded,
        _ => ErrorKind::Internal,
    }
}

fn io_kind(error: &io::Error) -> ErrorKind {
    match error.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => ErrorKind::DiskFull,
        io::ErrorKind::NotFound => ErrorKind::NotFound,
        _ => ErrorKind::Io,
    }
}
