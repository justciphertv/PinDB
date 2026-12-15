// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Mutation fuzzer for the PinCore decoders and the PinSQL front end (`sql_*` targets).
//!
//! `pinfuzz --target <name|all> --seconds N [--seed S] [--max-len L] [--out DIR]
//! [--alloc-limit-mib M] [--paranoid]`
//!
//! The fuzzer has no coverage feedback. It mutates the seed corpus and the
//! files in `crates/pinfuzz/corpus/<target>/`, then runs each case under
//! `catch_unwind`. Failures and hangs are written to the output directory.

mod alloc;
mod sql;
mod sql_corpus;

use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::Write,
    panic::{self, AssertUnwindSafe},
    path::{Path, PathBuf},
    process::ExitCode,
    sync::{
        Mutex, MutexGuard, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use pincore::fuzzing::{self, Rng, TARGETS as PINCORE_TARGETS};

#[global_allocator]
static GLOBAL: alloc::Counting = alloc::Counting;

const HANG_LIMIT: Duration = Duration::from_secs(2);
const CORPUS_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/corpus");
const CSV_HEADER: &str = "target,seconds,executions,execs_per_sec,corpus_seeds,unique_panics,hangs,alloc_failures,peak_case_bytes,seed";

struct Options {
    target: String,
    seconds: f64,
    seed: u64,
    max_len: usize,
    out: PathBuf,
    alloc_limit_mib: usize,
    paranoid: bool,
}

/// Latest case, read by the watchdog so a hang can be saved.
struct Current {
    target: &'static str,
    input: Vec<u8>,
    started: Instant,
    number: u64,
    seed: u64,
}

static CURRENT: Mutex<Option<Current>> = Mutex::new(None);
static CASE_ACTIVE: AtomicBool = AtomicBool::new(false);
static OUT_DIR: OnceLock<PathBuf> = OnceLock::new();
/// Panic message and location, filled by the panic hook.
static LAST_PANIC: Mutex<Option<(String, String)>> = Mutex::new(None);

#[derive(Default)]
struct Stats {
    executions: u64,
    locations: HashSet<String>,
    alloc_failures: u64,
    peak: usize,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn main() -> ExitCode {
    let run = run();
    let cleanup = sql::finish_exec();
    for error in [&run, &cleanup]
        .into_iter()
        .filter_map(|result| result.as_ref().err())
    {
        eprintln!("pinfuzz: {error}");
    }
    if run.is_ok() && cleanup.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

fn usage() -> &'static str {
    "usage: pinfuzz --target <name|all> --seconds N [--seed S] [--max-len L] \
     [--out DIR] [--alloc-limit-mib M] [--paranoid]"
}

fn parse_args() -> Result<Options, String> {
    let mut options = Options {
        target: "all".to_owned(),
        seconds: 10.0,
        seed: 1,
        max_len: 16 * 1024,
        out: PathBuf::from("target/pinfuzz"),
        alloc_limit_mib: 64,
        paranoid: false,
    };
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = |name: &str| {
            args.next()
                .ok_or_else(|| format!("{name} needs a value\n{}", usage()))
        };
        match flag.as_str() {
            "--target" => options.target = value("--target")?,
            "--seconds" => {
                options.seconds = value("--seconds")?
                    .parse()
                    .map_err(|_| "--seconds must be a number".to_owned())?;
            }
            "--seed" => {
                options.seed = value("--seed")?
                    .parse()
                    .map_err(|_| "--seed must be an integer".to_owned())?;
            }
            "--max-len" => {
                options.max_len = value("--max-len")?
                    .parse()
                    .map_err(|_| "--max-len must be an integer".to_owned())?;
            }
            "--out" => options.out = PathBuf::from(value("--out")?),
            "--alloc-limit-mib" => {
                options.alloc_limit_mib = value("--alloc-limit-mib")?
                    .parse()
                    .map_err(|_| "--alloc-limit-mib must be an integer".to_owned())?;
            }
            "--paranoid" => options.paranoid = true,
            "--help" | "-h" => return Err(usage().to_owned()),
            other => return Err(format!("unknown argument {other}\n{}", usage())),
        }
    }
    if !options.seconds.is_finite() || options.seconds <= 0.0 {
        return Err("--seconds must be positive".to_owned());
    }
    if options.max_len == 0 || options.alloc_limit_mib == 0 {
        return Err("--max-len and --alloc-limit-mib must be positive".to_owned());
    }
    Ok(options)
}

type Target = (&'static str, fn(&[u8]));

/// Every target: the PinCore decoders followed by the PinSQL targets.
fn all_targets() -> Vec<Target> {
    PINCORE_TARGETS
        .iter()
        .chain(sql::TARGETS)
        .copied()
        .collect()
}

/// Seeds for a target. SQL targets share one corpus.
fn seeds_for(name: &str) -> Vec<Vec<u8>> {
    if sql::is_sql(name) {
        sql::seeds()
    } else {
        fuzzing::seeds(name)
    }
}

/// Validity check for a seed. SQL seeds include malformed inputs on purpose, so they have no
/// validity check here. `crates/pinsql/tests/sql_corruption.rs` checks the valid ones.
fn accepts_for(name: &str, seed: &[u8]) -> Option<bool> {
    if sql::is_sql(name) {
        None
    } else {
        fuzzing::accepts(name, seed)
    }
}

fn select_targets(name: &str) -> Result<Vec<Target>, String> {
    let targets = all_targets();
    if name == "all" {
        return Ok(targets);
    }
    let selected: Vec<_> = targets
        .iter()
        .copied()
        .filter(|(target, _)| *target == name)
        .collect();
    if selected.is_empty() {
        let known: Vec<_> = targets.iter().map(|(target, _)| *target).collect();
        return Err(format!(
            "unknown target {name}; known: all, {}",
            known.join(", ")
        ));
    }
    Ok(selected)
}

fn install_panic_hook() {
    panic::set_hook(Box::new(|info| {
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|text| (*text).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "non-string panic payload".to_owned());
        let location = info.location().map_or_else(
            || "unknown".to_owned(),
            |at| format!("{}:{}", at.file(), at.line()),
        );
        if !CASE_ACTIVE.load(Ordering::Acquire) {
            // Outside a case the panic is a harness bug, so report it directly.
            eprintln!("pinfuzz: panic outside a fuzz case at {location}: {message}");
        }
        *lock(&LAST_PANIC) = Some((message, location));
    }));
}

/// Saves the running input and exits with code 3 when one case runs too long.
/// A stuck thread cannot be interrupted, so the process has to end.
fn start_watchdog() {
    thread::spawn(|| {
        loop {
            thread::sleep(Duration::from_millis(50));
            if !CASE_ACTIVE.load(Ordering::Acquire) {
                continue;
            }
            let finding = {
                let mut slot = lock(&CURRENT);
                take_overdue(&mut slot, &CASE_ACTIVE, Instant::now()).map(|(current, elapsed)| {
                    let detail = timeout_detail(&current, elapsed, "still running");
                    (current, detail)
                })
            };
            if let (Some((current, detail)), Some(out)) = (finding, OUT_DIR.get()) {
                match save(out, current.target, "hang", &current.input, &detail) {
                    Ok(path) => eprintln!(
                        "pinfuzz: {} timed out: {detail}{}",
                        current.target,
                        path.display()
                    ),
                    Err(error) => eprintln!(
                        "pinfuzz: {} timed out: {detail}saving input failed: {error}",
                        current.target
                    ),
                }
                std::process::exit(3);
            }
        }
    });
}

fn take_overdue(
    slot: &mut Option<Current>,
    active: &AtomicBool,
    now: Instant,
) -> Option<(Current, Duration)> {
    let elapsed = now.saturating_duration_since(slot.as_ref()?.started);
    if elapsed > HANG_LIMIT && active.load(Ordering::Acquire) {
        return slot.take().map(|current| (current, elapsed));
    }
    None
}

fn timeout_detail(current: &Current, elapsed: Duration, outcome: &str) -> String {
    let mut detail = format!(
        "case {} (seed {}) {outcome} after {:.3} s (deadline {:.3} s)\n",
        current.number,
        current.seed,
        elapsed.as_secs_f64(),
        HANG_LIMIT.as_secs_f64()
    );
    if current.target == "sql_exec" {
        detail.push_str("last SQL execution phase: ");
        detail.push_str(sql::exec_phase());
        detail.push('\n');
    }
    detail
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// Writes `<out>/<target>/<kind>-<hash>.bin` and a matching `.txt` note.
fn save(
    out: &Path,
    target: &str,
    kind: &str,
    input: &[u8],
    detail: &str,
) -> std::io::Result<PathBuf> {
    let directory = out.join(target);
    fs::create_dir_all(&directory)?;
    let stem = format!("{kind}-{:016x}", fnv1a(input));
    let binary = directory.join(format!("{stem}.bin"));
    fs::write(&binary, input)?;
    fs::write(
        directory.join(format!("{stem}.txt")),
        format!("target: {target}\nbytes: {}\n{detail}", input.len()),
    )?;
    Ok(binary)
}

fn load_corpus_directory(target: &str) -> Result<Vec<Vec<u8>>, String> {
    let directory = Path::new(CORPUS_DIR).join(target);
    let Ok(entries) = fs::read_dir(&directory) else {
        return Ok(Vec::new());
    };
    let mut inputs = Vec::new();
    for entry in entries {
        let path = entry.map_err(|error| error.to_string())?.path();
        if path.is_file() {
            inputs.push(fs::read(&path).map_err(|error| format!("{}: {error}", path.display()))?);
        }
    }
    Ok(inputs)
}

fn run() -> Result<(), String> {
    let options = parse_args()?;
    let targets = select_targets(&options.target)?;
    alloc::set_limit(options.alloc_limit_mib << 20);
    install_panic_hook();
    OUT_DIR.get_or_init(|| options.out.clone());
    fs::create_dir_all(&options.out)
        .map_err(|error| format!("{}: {error}", options.out.display()))?;
    sql::set_scratch_root(options.out.clone());
    start_watchdog();

    let budget = Duration::from_secs_f64(options.seconds / targets.len() as f64);
    println!("{CSV_HEADER}");
    for (name, target) in targets {
        let row = fuzz_target(name, target, &options, budget)?;
        println!("{row}");
        append_summary(&options.out, &row)?;
    }
    Ok(())
}

fn append_summary(out: &Path, row: &str) -> Result<(), String> {
    let path = out.join("summary.csv");
    let fresh = match fs::metadata(&path) {
        Ok(meta) => meta.len() == 0,
        Err(_) => true,
    };
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    if fresh {
        writeln!(file, "{CSV_HEADER}").map_err(|error| error.to_string())?;
    }
    writeln!(file, "{row}").map_err(|error| error.to_string())
}

fn fuzz_target(
    name: &'static str,
    target: fn(&[u8]),
    options: &Options,
    budget: Duration,
) -> Result<String, String> {
    let mut corpus = seeds_for(name);
    corpus.extend(load_corpus_directory(name)?);
    if corpus.is_empty() {
        return Err(format!("{name} has no seeds or corpus files"));
    }
    let seed_count = corpus.len();

    // Seeds run unmutated first. Rejecting a seed means the seed is wrong.
    for (index, seed) in corpus.iter().enumerate() {
        match panic::catch_unwind(AssertUnwindSafe(|| accepts_for(name, seed))) {
            Ok(Some(true) | None) => {}
            Ok(_) => eprintln!(
                "pinfuzz: {name}: seed {index} ({} bytes) is rejected by its decoder (harness bug)",
                seed.len()
            ),
            Err(_) => eprintln!("pinfuzz: {name}: seed {index} panics (harness bug)"),
        }
    }

    let mut stats = Stats::default();
    let mut rng = Rng::new(options.seed);
    let started = Instant::now();
    for seed in &corpus {
        run_case(name, target, seed, options, &mut stats)?;
    }
    while started.elapsed() < budget {
        let mut input = corpus[rng.below(corpus.len())].clone();
        fuzzing::mutate(&mut rng, &mut input, &corpus, options.max_len);
        run_case(name, target, &input, options, &mut stats)?;
    }
    let elapsed = started.elapsed().as_secs_f64();
    let rate = stats.executions as f64 / elapsed.max(f64::EPSILON);
    Ok(format!(
        "{name},{elapsed:.2},{},{rate:.1},{seed_count},{},0,{},{},{}",
        stats.executions,
        stats.locations.len(),
        stats.alloc_failures,
        stats.peak,
        options.seed,
    ))
}

fn run_case(
    name: &'static str,
    target: fn(&[u8]),
    input: &[u8],
    options: &Options,
    stats: &mut Stats,
) -> Result<(), String> {
    if options.paranoid {
        let directory = options.out.join(name);
        fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
        fs::write(directory.join("pending.bin"), input).map_err(|error| error.to_string())?;
    }
    let captured = input.to_vec();
    let base = alloc::begin_case();
    let started = Instant::now();
    {
        let mut current = lock(&CURRENT);
        if name == "sql_exec" {
            sql::schedule_exec_case();
        }
        *current = Some(Current {
            target: name,
            input: captured,
            started,
            number: stats.executions + 1,
            seed: options.seed,
        });
        CASE_ACTIVE.store(true, Ordering::Release);
    }
    let result = panic::catch_unwind(AssertUnwindSafe(|| target(input)));
    let elapsed = started.elapsed();
    CASE_ACTIVE.store(false, Ordering::Release);
    stats.peak = stats.peak.max(alloc::peak_since(base));
    stats.executions += 1;
    let excess = alloc::take_excess();

    match result {
        Err(_) => {
            let (message, location) = lock(&LAST_PANIC)
                .take()
                .unwrap_or_else(|| ("unknown".to_owned(), "unknown".to_owned()));
            // Keep the first input for each panic location.
            if stats.locations.insert(location.clone()) {
                let detail = format!("panic at {location}: {message}\n");
                let path = save(&options.out, name, "crash", input, &detail)
                    .map_err(|error| error.to_string())?;
                eprintln!(
                    "pinfuzz: {name}: panic at {location}: {message} ({})",
                    path.display()
                );
            }
        }
        Ok(()) => {
            if let Some(size) = excess {
                stats.alloc_failures += 1;
                let detail = format!("allocation of {size} bytes exceeded the limit\n");
                save(&options.out, name, "alloc", input, &detail)
                    .map_err(|error| error.to_string())?;
            }
        }
    }
    if elapsed > HANG_LIMIT {
        let mut slot = lock(&CURRENT);
        // A watchdog that already took the case owns its reporting.
        if let Some(current) = slot.take() {
            let detail = timeout_detail(&current, elapsed, "finished");
            let path = save(&options.out, name, "overrun", input, &detail)
                .map_err(|error| format!("{detail}saving input failed: {error}"))?;
            return Err(format!("{name}: {detail}input saved to {}", path.display()));
        }
    }
    Ok(())
}

#[cfg(test)]
mod watchdog_tests {
    use super::*;

    fn probe(started: Instant, number: u64) -> Option<Current> {
        Some(Current {
            target: "sql_exec",
            input: vec![number as u8],
            started,
            number,
            seed: 20261213,
        })
    }

    #[test]
    fn watchdog_deadline_follows_the_case_after_rollover() {
        let first_started = Instant::now();
        let now = first_started + Duration::from_secs(3);
        let mut current = probe(now - Duration::from_millis(10), 2);
        let active = AtomicBool::new(true);
        assert!(take_overdue(&mut current, &active, now).is_none());
        assert_eq!(current.unwrap().number, 2);
    }

    #[test]
    fn watchdog_reports_and_owns_an_active_overdue_case() {
        let started = Instant::now();
        let mut current = probe(started, 1);
        let active = AtomicBool::new(true);
        let now = started + HANG_LIMIT + Duration::from_millis(1);
        let (case, elapsed) = take_overdue(&mut current, &active, now).unwrap();
        assert_eq!(case.input, [1]);
        assert_eq!(elapsed, HANG_LIMIT + Duration::from_millis(1));
        assert!(take_overdue(&mut current, &active, now).is_none());
    }

    #[test]
    fn watchdog_leaves_completed_cases_for_the_runner() {
        let started = Instant::now();
        let now = started + HANG_LIMIT + Duration::from_millis(1);
        let mut current = probe(started, 1);
        let active = AtomicBool::new(false);
        assert!(take_overdue(&mut current, &active, now).is_none());
        assert_eq!(current.unwrap().number, 1);
    }
}
