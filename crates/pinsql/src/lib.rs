// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! PinSQL: PinDB's native SQL frontend.
//!
//! The pipeline is lexer → parser → AST → binder → logical plan → executor. See
//! `docs/SQL_ARCHITECTURE.md`.

pub mod ast;
pub mod binder;
mod error;
pub mod exec;
pub mod lexer;
mod limits;
pub mod parser;
pub mod plan;
pub mod prepared;
mod span;

pub use lexer::{Keyword, Token, TokenKind, tokenize};
pub use parser::{parse, parse_script};

pub use binder::{Catalog, MemoryCatalog, bind};
pub use error::{Error, ErrorKind, Result};
pub use exec::{CancelToken, QueryResult, Session, set_spill_directory, spill_directory};
pub use limits::{Limits, MAX_JOINED_TABLES};
pub use plan::{AccessPath, KeyBound, LogicalPlan, PlanNode, TransactionControl, plan};
pub use prepared::{PreparedStatement, ResultColumn, Revalidation, prepare};
pub use span::Span;
