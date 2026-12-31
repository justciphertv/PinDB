// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

/// Most tables one `SELECT` can name: the `FROM` table and its joins. SQLite allows the same
/// number.
pub const MAX_JOINED_TABLES: usize = 64;

/// Resource limits applied while lexing, parsing and binding SQL.
///
/// Exceeding a limit returns [`ErrorKind::LimitExceeded`](crate::ErrorKind::LimitExceeded).
///
/// Thread stack: with the default limits, the largest statements (a join of
/// [`MAX_JOINED_TABLES`] tables, or an expression [`Limits::max_expression_depth`] deep) run on
/// a 1 MiB thread stack in a release build. A debug build's frames are several times larger and
/// need about 2 MiB, the stack Rust gives a new thread by default; a 1 MiB stack overflows
/// there. Raising `max_expression_depth` raises what either needs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits {
    /// Maximum SQL source length in bytes. Must not exceed `u32::MAX`.
    pub max_sql_bytes: usize,
    /// Maximum tokens in one source text.
    pub max_tokens: usize,
    /// Maximum expression nesting depth (also bounds parser recursion).
    pub max_expression_depth: usize,
    /// Maximum parameters in one statement.
    pub max_parameters: usize,
    /// Maximum items in one list: columns, select items, assignments, values in a row.
    pub max_list_items: usize,
    /// Maximum rows in one `INSERT ... VALUES`.
    pub max_insert_rows: usize,
    /// Maximum bytes of row values one statement holds in memory: the rows a `SELECT` returns
    /// through `execute`, and the target rows an `UPDATE` or `DELETE` collects before writing.
    /// Each row is charged its vector header, one `Value` slot per column and its TEXT and BLOB
    /// bytes. Row visits use their own per-row budget instead.
    pub max_result_bytes: usize,
    /// Bytes of empty result chunks one thread may keep for reuse after a materialized `SELECT`
    /// result is dropped, counted by allocation capacity. At most
    /// [`MAX_THREAD_CHUNKS`](crate::exec::MAX_THREAD_CHUNKS) chunks of 125 KiB are kept whatever
    /// this allows. Zero disables the cache for results of this session. Cached chunks hold no
    /// values; see `docs/QUERY_MEMORY.md`.
    pub result_cache_thread_bytes: usize,
    /// Bytes of cached result chunks all threads together may keep. Zero disables the cache for
    /// results of this session.
    pub result_cache_process_bytes: usize,
    /// Bytes of rows a sort or a hash join holds in memory before it writes them to temporary
    /// files in the [spill directory](crate::set_spill_directory), counted as for
    /// `max_result_bytes`. `usize::MAX`, or no spill directory, keeps them in memory, up to
    /// `max_result_bytes`. Top-k sorts (`ORDER BY ... LIMIT`) hold O(limit) rows and never spill.
    pub spill_threshold_bytes: usize,
    /// Most bytes one statement writes to temporary files.
    pub max_spill_bytes: u64,
}

impl Limits {
    pub const DEFAULT: Limits = Limits {
        max_sql_bytes: 1 << 20,
        max_tokens: 65_536,
        max_expression_depth: 128,
        max_parameters: 1_024,
        max_list_items: 4_096,
        max_insert_rows: 4_096,
        max_result_bytes: 256 << 20,
        result_cache_thread_bytes: 512 << 10,
        result_cache_process_bytes: 16 << 20,
        spill_threshold_bytes: 128 << 20,
        max_spill_bytes: 16 << 30,
    };
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}
