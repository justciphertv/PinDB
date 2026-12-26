// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Fixed-seed corruption suite for the SQL front end: lexer, parser, binder and planner.
//!
//! This is the regression counterpart of the `sql_*` targets in `crates/pinfuzz`. It mutates the
//! same seed corpus (`crates/pinfuzz/src/sql_corpus.rs`, included below) with a deterministic
//! generator and requires that no input panics. Malformed input must return `Err`. Every valid
//! seed must parse. Runs in well under 10 s in a debug build.

#[path = "../../pinfuzz/src/sql_corpus.rs"]
mod sql_corpus;

use pincore::relational::{Column, DataType, TableDefinition, Value};
use pinsql::{Limits, MemoryCatalog, bind, lexer::tokenize_bytes, parse_script, plan::plan};

/// The same tight limits the fuzz targets use.
const LIMITS: Limits = Limits {
    max_sql_bytes: 64 * 1024,
    max_tokens: 4_096,
    max_expression_depth: 64,
    max_parameters: 64,
    max_list_items: 256,
    max_insert_rows: 64,
    max_result_bytes: 1 << 20,
    result_cache_thread_bytes: 0,
    result_cache_process_bytes: 0,
    spill_threshold_bytes: usize::MAX,
    max_spill_bytes: 0,
};

const CASES_PER_TARGET: usize = 2_000;
const MAX_MUTANT_BYTES: usize = 32 * 1024;

/// xorshift64*, fixed seed. Same inputs on every run.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next_u64() % bound as u64) as usize
    }
}

const INTERESTING: &[u8] = b"'\"()$?,;.-+*/%|<>=!X x0 9\n\r\t\x00\x7f\x80\xff";

fn mutate(rng: &mut Rng, seeds: &[Vec<u8>], input: &mut Vec<u8>) {
    for _ in 0..1 + rng.below(4) {
        match rng.below(8) {
            0 if !input.is_empty() => {
                let at = rng.below(input.len());
                input[at] ^= 1 << rng.below(8);
            }
            1 if !input.is_empty() => {
                let at = rng.below(input.len());
                input[at] = INTERESTING[rng.below(INTERESTING.len())];
            }
            2 if !input.is_empty() => {
                let start = rng.below(input.len());
                let end = (start + 1 + rng.below(16)).min(input.len());
                input.drain(start..end);
            }
            3 => {
                let at = rng.below(input.len() + 1);
                let byte = INTERESTING[rng.below(INTERESTING.len())];
                input.insert(at, byte);
            }
            4 => {
                let other = &seeds[rng.below(seeds.len())];
                if !other.is_empty() {
                    let start = rng.below(other.len());
                    let end = (start + 1 + rng.below(64)).min(other.len());
                    let at = rng.below(input.len() + 1);
                    let splice = other[start..end].to_vec();
                    input.splice(at..at, splice);
                }
            }
            5 if !input.is_empty() => {
                let start = rng.below(input.len());
                let end = (start + 1 + rng.below(64)).min(input.len());
                let copy = input[start..end].to_vec();
                let at = rng.below(input.len() + 1);
                input.splice(at..at, copy);
            }
            6 => {
                let keep = rng.below(input.len() + 1);
                input.truncate(keep);
            }
            _ => {
                let at = rng.below(input.len() + 1);
                input.insert(at, b'(');
                let at = rng.below(input.len() + 1);
                input.insert(at, b')');
            }
        }
    }
    input.truncate(MAX_MUTANT_BYTES);
}

fn seeds() -> Vec<Vec<u8>> {
    let mut all = sql_corpus::valid();
    all.extend(sql_corpus::hostile());
    all
}

fn text(input: &[u8]) -> std::borrow::Cow<'_, str> {
    match std::str::from_utf8(input) {
        Ok(text) => std::borrow::Cow::Borrowed(text),
        Err(_) => String::from_utf8_lossy(input),
    }
}

/// The fixed catalog bind and plan run against. It mirrors `crates/pinfuzz/src/sql.rs`.
fn catalog() -> MemoryCatalog {
    let mut catalog = MemoryCatalog::new();
    catalog.create_schema("s").unwrap();
    let tables = [
        (
            "public",
            "accounts",
            vec![
                Column::new("id", DataType::Int64),
                Column::new("name", DataType::Text).nullable(),
                Column::new("balance", DataType::Int64).with_default(Value::Int64(0)),
            ],
            vec![0],
        ),
        (
            "public",
            "ledger",
            vec![
                Column::new("day", DataType::Int32),
                Column::new("seq", DataType::Int64),
                Column::new("memo", DataType::Text).nullable(),
                Column::new("amount", DataType::Int64),
            ],
            vec![0, 1],
        ),
        (
            "public",
            "types_all",
            vec![
                Column::new("k", DataType::Int64),
                Column::new("b", DataType::Boolean),
                Column::new("t", DataType::Int8).nullable(),
                Column::new("s", DataType::Int16).nullable(),
                Column::new("i", DataType::Int32).nullable(),
                Column::new("u", DataType::UInt64).nullable(),
                Column::new("r", DataType::Float32).nullable(),
                Column::new("d", DataType::Float64).nullable(),
                Column::new("x", DataType::Text).nullable(),
                Column::new("y", DataType::Blob).nullable(),
            ],
            vec![0],
        ),
        (
            "s",
            "t",
            vec![
                Column::new("a", DataType::Int64),
                Column::new("b", DataType::Blob).nullable(),
            ],
            vec![0],
        ),
    ];
    for (schema, name, columns, primary) in tables {
        catalog
            .create_table(
                schema,
                name,
                TableDefinition::new(columns, primary).unwrap(),
            )
            .unwrap();
    }
    catalog
}

fn lex(input: &[u8]) {
    if let Ok(tokens) = tokenize_bytes(input, &LIMITS) {
        let mut previous_end = 0;
        for token in tokens {
            assert!(token.span.start >= previous_end, "spans out of order");
            assert!(token.span.end > token.span.start, "empty span");
            assert!(token.span.end as usize <= input.len(), "span past input");
            previous_end = token.span.end;
        }
    }
}

fn parse(input: &[u8]) {
    let _ = parse_script(&text(input), &LIMITS);
}

fn bind_statements(input: &[u8]) {
    if let Ok(statements) = parse_script(&text(input), &LIMITS) {
        for statement in statements.iter().take(32) {
            let _ = bind(statement, &mut catalog());
        }
    }
}

fn plan_statements(input: &[u8]) {
    if let Ok(statements) = parse_script(&text(input), &LIMITS) {
        for statement in statements.iter().take(32) {
            if let Ok(bound) = bind(statement, &mut catalog()) {
                let _ = plan(bound);
            }
        }
    }
}

const TARGETS: &[fn(&[u8])] = &[lex, parse, bind_statements, plan_statements];

#[test]
fn every_valid_seed_parses() {
    for (index, seed) in sql_corpus::valid().iter().enumerate() {
        let sql = text(seed);
        if let Err(error) = parse_script(&sql, &LIMITS) {
            panic!("valid seed {index} does not parse: {error}: {sql}");
        }
    }
}

#[test]
fn every_seed_is_safe_on_every_target() {
    let seeds = seeds();
    for target in TARGETS {
        for seed in &seeds {
            target(seed);
        }
    }
}

#[test]
fn mutated_seeds_never_panic() {
    let seeds = seeds();
    for target in TARGETS {
        let mut rng = Rng(0x5eed_c0de_2026_1213);
        for _ in 0..CASES_PER_TARGET {
            let mut input = seeds[rng.below(seeds.len())].clone();
            mutate(&mut rng, &seeds, &mut input);
            target(&input);
        }
    }
}
