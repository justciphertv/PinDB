// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Profiling harness for PinDB. Not a benchmark of record: the counting allocator adds a few
//! nanoseconds per allocation, so compare its numbers with each other, not with `sqlbench`.
//!
//! Usage: `pinprofile rows`, `pinprofile memory`, `pinprofile frontend`, `pinprofile results`, `pinprofile barrier`, `pinprofile commitproto` (experimental durable-commit prototype, bench and sim), `pinprofile batch`, `pinprofile commit`, `pinprofile checkpoint`, `pinprofile workers`, `pinprofile snapio`, `pinprofile lookup`, `pinprofile projection` `pinprofile startup` or `pinprofile writepath` (per-row write-path phase breakdown, see `docs/WRITE_PATH_PROFILE.md`). The work directory must come from `PINBENCH_WORK_DIR`; each run
//! creates and removes its own subdirectory there.

mod alloc;
mod barrier;
mod batch;
mod cache_cfg;
mod checkpoint;
mod commit;
mod commitproto;
mod compactidx;
mod compactproto;
mod density;
mod fill;
mod fixture;
mod frontend;
mod lookup;
mod memory;
mod projection;
mod results;
mod rowfmt;
mod rows;
mod snapio;
mod startup;
mod walproto;
mod workers;
mod writepath;

use std::{
    env, fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

use fixture::BenchResult;

#[global_allocator]
static GLOBAL: alloc::Counting = alloc::Counting;

fn main() -> BenchResult<()> {
    let command = env::args().nth(1).unwrap_or_default();
    if command == "startup-dirty" {
        // Child of `startup`: works in the parent's directory and exits without cleanup.
        return startup::dirty_child();
    }
    let base = PathBuf::from(
        env::var_os("PINBENCH_WORK_DIR").ok_or("PINBENCH_WORK_DIR must name a directory")?,
    );
    if !base.is_dir() {
        return Err(format!("{} is not a directory", base.display()).into());
    }
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let scratch = base.join(format!("pinprofile-{}-{nonce}", std::process::id()));
    fs::create_dir(&scratch)?;
    let outcome = match command.as_str() {
        "rows" => rows::run(&scratch),
        "rowfmt" => rowfmt::run(&scratch),
        "memory" => memory::run(&scratch),
        "frontend" => frontend::run(&scratch),
        "results" => results::run(&scratch),
        "barrier" => barrier::run(&scratch),
        "batch" => batch::run(&scratch),
        "fill" => fill::run(&scratch),
        "commit" => commit::run(&scratch),
        "commitproto" => commitproto::run(&scratch),
        "density" => density::run(&scratch),
        "checkpoint" => checkpoint::run(&scratch),
        "workers" => workers::run(&scratch),
        "snapio" => snapio::run(&scratch),
        "walproto" => walproto::run(&scratch),
        "compactidx" => compactidx::run(),
        "compactproto" => compactproto::run(&scratch),
        "lookup" => lookup::run(&scratch),
        "projection" => projection::run(&scratch),
        "startup" => startup::run(&scratch),
        "writepath" => writepath::run(&scratch),
        _ => Err(
            "usage: pinprofile rows|memory|frontend|results|barrier|batch|commit|workers".into(),
        ),
    };
    let _ = fs::remove_dir_all(&scratch);
    outcome
}
