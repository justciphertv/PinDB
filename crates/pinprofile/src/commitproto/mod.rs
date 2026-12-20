// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `pinprofile commitproto`: EXPERIMENTAL durable-commit architecture prototype.
//!
//! Isolated from the engine: nothing in `pincore` calls this code, no production persistence
//! barrier is touched and no persistent format is proposed for adoption. See
//! `docs/research/DURABLE_COMMIT_ARCHITECTURE.md` and `docs/research/SINGLE_FLUSH_COMMIT.md`.
//!
//! * `pinprofile commitproto bench` (default): flush physics and commit latency, see `bench.rs`.
//! * `pinprofile commitproto sim`: fault-injection results for the single-flush record.

mod bench;
mod format;
mod sim;

use std::{env, path::Path};

use crate::fixture::BenchResult;

pub fn run(scratch: &Path) -> BenchResult<()> {
    match env::args().nth(2).as_deref().unwrap_or("bench") {
        "bench" => bench::run(scratch),
        "sim" => {
            println!(
                "suite,cases,accepted_exact,rejected_incomplete,detected_errors,silent_losses,max_silent_window"
            );
            for s in sim::run_all()? {
                println!(
                    "{},{},{},{},{},{},{}",
                    s.suite,
                    s.cases,
                    s.accepted_exact,
                    s.rejected_incomplete,
                    s.detected_errors,
                    s.silent_losses,
                    s.max_silent_window
                );
            }
            println!("verdict=PASS");
            Ok(())
        }
        _ => Err("usage: pinprofile commitproto [bench|sim]".into()),
    }
}
