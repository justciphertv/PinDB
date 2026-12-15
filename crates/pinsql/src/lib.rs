// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! PinSQL: PinDB's native SQL frontend.
//!
//! The pipeline is lexer → parser → AST → binder → logical plan → executor. See
//! `docs/SQL_ARCHITECTURE.md`.

pub mod ast;
mod error;
pub mod lexer;
mod limits;
mod span;

pub use lexer::{Keyword, Token, TokenKind, tokenize};

pub use error::{Error, ErrorKind, Result};
pub use limits::Limits;
pub use span::Span;
