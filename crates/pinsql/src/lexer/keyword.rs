// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The reserved words listed in `docs/SQL_GRAMMAR.md`. Keep this table in sync with that list.

/// Length in bytes of the longest reserved word (`TRANSACTION`). Lets lookup use a stack buffer.
const MAX_LEN: usize = 11;

macro_rules! keywords {
    ($($variant:ident => $text:literal),* $(,)?) => {
        /// A reserved word. [`Keyword::as_str`] gives the canonical upper-case spelling.
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        pub enum Keyword {
            $($variant),*
        }

        impl Keyword {
            /// Looks up `text` ASCII case-insensitively. Allocates nothing. Returns `None` for
            /// anything that is not exactly a reserved word.
            pub fn from_ident(text: &str) -> Option<Keyword> {
                if text.len() > MAX_LEN {
                    return None;
                }
                let mut buf = [0u8; MAX_LEN];
                let upper = &mut buf[..text.len()];
                upper.copy_from_slice(text.as_bytes());
                upper.make_ascii_uppercase();
                // Uppercasing ASCII keeps valid UTF-8, so this does not fail.
                match std::str::from_utf8(upper).ok()? {
                    $($text => Some(Keyword::$variant),)*
                    _ => None,
                }
            }

            /// The canonical upper-case spelling, for example `"SELECT"`.
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Keyword::$variant => $text),*
                }
            }
        }
    };
}

keywords! {
    Add => "ADD",
    All => "ALL",
    Alter => "ALTER",
    And => "AND",
    As => "AS",
    Asc => "ASC",
    Begin => "BEGIN",
    Between => "BETWEEN",
    BigInt => "BIGINT",
    Blob => "BLOB",
    Boolean => "BOOLEAN",
    By => "BY",
    Bytea => "BYTEA",
    Cast => "CAST",
    Column => "COLUMN",
    Commit => "COMMIT",
    Create => "CREATE",
    Default => "DEFAULT",
    Delete => "DELETE",
    Desc => "DESC",
    Distinct => "DISTINCT",
    Double => "DOUBLE",
    Drop => "DROP",
    Exists => "EXISTS",
    False => "FALSE",
    Float => "FLOAT",
    From => "FROM",
    Group => "GROUP",
    Having => "HAVING",
    If => "IF",
    In => "IN",
    Insert => "INSERT",
    Int => "INT",
    Integer => "INTEGER",
    Into => "INTO",
    Is => "IS",
    Join => "JOIN",
    Key => "KEY",
    Like => "LIKE",
    Limit => "LIMIT",
    Not => "NOT",
    Null => "NULL",
    Offset => "OFFSET",
    On => "ON",
    Or => "OR",
    Order => "ORDER",
    Precision => "PRECISION",
    Primary => "PRIMARY",
    Real => "REAL",
    Release => "RELEASE",
    Rollback => "ROLLBACK",
    Savepoint => "SAVEPOINT",
    Select => "SELECT",
    Set => "SET",
    SmallInt => "SMALLINT",
    Table => "TABLE",
    Text => "TEXT",
    TinyInt => "TINYINT",
    To => "TO",
    Transaction => "TRANSACTION",
    True => "TRUE",
    UBigInt => "UBIGINT",
    Unique => "UNIQUE",
    Update => "UPDATE",
    Values => "VALUES",
    Varchar => "VARCHAR",
    Where => "WHERE",
    Work => "WORK",
}
