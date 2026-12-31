// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! `pinpower`: durability qualification harness for PinDB. See
//! `docs/PHYSICAL_DURABILITY_TESTING.md` for what each failure method can establish and for the
//! physical power-interruption procedure. The harness itself never cuts power.
//!
//! ```text
//! pinpower init         --db DIR
//! pinpower run          --db DIR (--ledger FILE | --ledger-tcp HOST:PORT) [--writers N]
//!                       [--seconds S] [--allow-same-device] [--checkpoint-mib M] [--wal v1|v2] [--no-wal-reuse]
//!                       [--one-flush]
//! pinpower verify       --db DIR --ledger FILE [--cycles K]
//! pinpower ledger-server --listen ADDR --ledger FILE
//! pinpower kill-cycles  --db DIR --ledger FILE [--cycles N] [--writers N]
//!                       [--min-ms MS] [--max-ms MS] [--seed S] [--checkpoint-mib M]
//!                       [--wal v1|v2] [--no-wal-reuse] [--one-flush]
//! ```
//!
//! Output is `key=value` lines ending in `verdict=PASS` or `verdict=FAIL`; the process exits
//! non-zero on FAIL. WAL space reuse is on unless `--no-wal-reuse` is given (`--wal-reuse` is still
//! accepted and changes nothing).

mod ledger;
mod verify;
mod workload;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, ExitStatus, Stdio};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

pub type Fallible<T> = Result<T, Box<dyn std::error::Error>>;

const JOURNAL: &str = if cfg!(all(windows, feature = "windows-direct-journal")) {
    "direct"
} else {
    "buffered"
};

struct Args(HashMap<String, String>);

impl Args {
    fn parse(raw: &[String]) -> Fallible<Self> {
        let mut map = HashMap::new();
        let mut items = raw.iter();
        while let Some(flag) = items.next() {
            let name = flag
                .strip_prefix("--")
                .ok_or_else(|| format!("unexpected argument {flag}"))?;
            if matches!(
                name,
                "allow-same-device" | "wal-reuse" | "no-wal-reuse" | "one-flush"
            ) {
                map.insert(name.to_owned(), String::new());
            } else {
                let value = items
                    .next()
                    .ok_or_else(|| format!("--{name} needs a value"))?;
                map.insert(name.to_owned(), value.clone());
            }
        }
        Ok(Self(map))
    }

    fn path(&self, name: &str) -> Fallible<PathBuf> {
        Ok(PathBuf::from(
            self.0
                .get(name)
                .ok_or_else(|| format!("--{name} is required"))?,
        ))
    }

    fn num<T: std::str::FromStr>(&self, name: &str, default: T) -> Fallible<T>
    where
        T::Err: std::error::Error + 'static,
    {
        Ok(match self.0.get(name) {
            Some(v) => v.parse()?,
            None => default,
        })
    }

    fn has(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    fn value(&self, name: &str) -> Option<&str> {
        self.0.get(name).map(String::as_str)
    }
}

/// Whether two existing paths are on the same device, if that can be told.
fn same_device(a: &Path, b: &Path) -> Option<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some(std::fs::metadata(a).ok()?.dev() == std::fs::metadata(b).ok()?.dev())
    }
    #[cfg(not(unix))]
    {
        let prefix = |p: &Path| -> Option<String> {
            match std::fs::canonicalize(p).ok()?.components().next()? {
                std::path::Component::Prefix(prefix) => {
                    Some(prefix.as_os_str().to_string_lossy().to_lowercase())
                }
                _ => None,
            }
        };
        Some(prefix(a)? == prefix(b)?)
    }
}

fn main() -> ExitCode {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = raw.split_first() else {
        eprintln!("usage: pinpower init|run|verify|ledger-server|kill-cycles ...");
        return ExitCode::from(2);
    };
    let outcome = Args::parse(rest).and_then(|args| match command.as_str() {
        "init" => init(&args),
        "run" => run(&args),
        "verify" => verify_cmd(&args),
        "ledger-server" => {
            ledger::serve(
                &args.0.get("listen").cloned().unwrap_or_default(),
                &args.path("ledger")?,
            )?;
            Ok(true)
        }
        "kill-cycles" => kill_cycles(&args),
        _ => Err(format!("unknown command {command}").into()),
    });
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::from(2)
        }
    }
}

fn init(args: &Args) -> Fallible<bool> {
    let dir = args.path("db")?;
    workload::create(&dir)?;
    println!("init=ok journal={JOURNAL} db={}", dir.display());
    Ok(true)
}

fn run(args: &Args) -> Fallible<bool> {
    let dir = args.path("db")?;
    let writers: u32 = args.num("writers", 4)?;
    let seconds: f64 = args.num("seconds", 0.0)?;
    let sink = if let Some(address) = args.0.get("ledger-tcp") {
        ledger::Sink::tcp(address)?
    } else {
        let path = args.path("ledger")?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        match same_device(&dir, parent) {
            Some(false) => {}
            same if !args.has("allow-same-device") => {
                return Err(format!(
                    "the ledger must be on a different device from the database (same_device={same:?}); \
                     pass --allow-same-device only for process-termination tests"
                )
                .into());
            }
            _ => {}
        }
        ledger::Sink::file(&path)?
    };
    let checkpoint_mib = args
        .has("checkpoint-mib")
        .then(|| args.num("checkpoint-mib", 64))
        .transpose()?;
    let db = workload::open_with(
        &dir,
        checkpoint_mib,
        wal_format(args)?,
        !args.has("no-wal-reuse"),
        args.has("one-flush")
            .then_some(pincore::wal_tree::AnchorLag::DEFAULT),
    )?;
    #[cfg(feature = "test-hooks")]
    if let Some(marker) = std::env::var_os("PINPOWER_TEST_STALL") {
        std::fs::write(marker, b"ready")?;
        std::thread::sleep(Duration::from_secs(30));
        return Err("test child termination timed out".into());
    }
    let deadline = (seconds > 0.0).then(|| Instant::now() + Duration::from_secs_f64(seconds));
    let stop = AtomicBool::new(false);
    println!("run=start journal={JOURNAL} writers={writers}");
    let stats = workload::run(&db, &sink, writers, deadline, &stop)?;
    // Read before shutdown, whose own checkpoint would otherwise be included.
    let checkpoints = db.stats()?.checkpoint;
    db.shutdown()?;
    println!(
        "run=done commits={} retries={} automatic_checkpoints={} checkpoint_failures={}",
        stats.commits, stats.retries, checkpoints.automatic, checkpoints.failures
    );
    Ok(true)
}

/// `--wal v1` or `--wal v2`; without it, the default for new configurations (WAL v2, ADR 0034).
fn wal_format(args: &Args) -> Fallible<pincore::wal_v2::WalFormat> {
    match args.value("wal") {
        None => Ok(pincore::wal_v2::WalFormat::DEFAULT_NEW),
        Some("v1") => Ok(pincore::wal_v2::WalFormat::V1),
        Some("v2") => Ok(pincore::wal_v2::WalFormat::V2_DEFAULT),
        Some(other) => Err(format!("--wal must be v1 or v2, not {other}").into()),
    }
}

fn verify_cmd(args: &Args) -> Fallible<bool> {
    let dir = args.path("db")?;
    let marks = ledger::read(&args.path("ledger")?)?;
    let report = verify::verify(
        &dir,
        &marks,
        args.num("cycles", 3)?,
        verify::OpenMode::RepairTail,
    );
    println!("journal={JOURNAL}");
    for line in &report.lines {
        println!("{line}");
    }
    let pass = report.failures.is_empty();
    println!("verdict={}", if pass { "PASS" } else { "FAIL" });
    Ok(pass)
}

/// Process-termination qualification: repeatedly start `run` as a child process, kill it at a
/// random moment, and verify recovery. Establishes crash consistency against process death only.
fn kill_cycles(args: &Args) -> Fallible<bool> {
    let dir = args.path("db")?;
    let ledger_path = args.path("ledger")?;
    let cycles: u32 = args.num("cycles", 20)?;
    let writers: u32 = args.num("writers", 4)?;
    let min_ms: u64 = args.num("min-ms", 200)?;
    let max_ms: u64 = args.num("max-ms", 1500)?.max(min_ms + 1);
    let mut state: u64 = args.num("seed", 0x5eed_u64)? | 1;
    let checkpoint_mib: Option<u64> = args
        .has("checkpoint-mib")
        .then(|| args.num("checkpoint-mib", 64))
        .transpose()?;
    wal_format(args)?;
    if cycles == 0 || writers == 0 {
        return Err("kill-cycles requires nonzero cycles and writers".into());
    }

    if !workload::tree_path(&dir).exists() {
        workload::create(&dir)?;
    }
    let exe = std::env::current_exe()?;
    println!("kill-cycles journal={JOURNAL} cycles={cycles} writers={writers}");
    // Each cycle must add acknowledgements, not just re-verify old ones.
    let mut previous_acked: u64 = if ledger_path.exists() {
        ledger::read(&ledger_path)?.values().map(|m| m.acked).sum()
    } else {
        0
    };
    let mut repaired_cycles = 0_u32;
    for cycle in 1..=cycles {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let delay = min_ms + state % (max_ms - min_ms);
        let mut command = Command::new(&exe);
        command.args([
            "run",
            "--allow-same-device",
            "--writers",
            &writers.to_string(),
        ]);
        if let Some(mib) = checkpoint_mib {
            command.args(["--checkpoint-mib", &mib.to_string()]);
        }
        if let Some(format) = args.value("wal") {
            command.args(["--wal", format]);
        }
        if args.has("no-wal-reuse") {
            command.arg("--no-wal-reuse");
        }
        if args.has("one-flush") {
            command.arg("--one-flush");
        }
        let mut child = command
            .arg("--db")
            .arg(&dir)
            .arg("--ledger")
            .arg(&ledger_path)
            .stdout(Stdio::null())
            .spawn()?;
        #[cfg(feature = "test-hooks")]
        wait_for_test_child(&mut child)?;
        std::thread::sleep(Duration::from_millis(delay));
        let status = child
            .try_wait()
            .inspect_err(|_| cleanup_child(&mut child))?;
        if let Some(status) = status {
            eprintln!("FAIL: child exited before kill: {status}");
            println!("verdict=FAIL");
            return Ok(false);
        }
        if !kill_succeeded(kill_child(&mut child), || cleanup_child(&mut child)) {
            return Ok(false);
        }
        let status = child.wait().inspect_err(|_| cleanup_child(&mut child))?;
        if !was_killed(status) {
            eprintln!("FAIL: child exited during kill with unexpected status: {status}");
            println!("verdict=FAIL");
            return Ok(false);
        }
        let marks = ledger::read(&ledger_path)?;
        let report = verify::verify(&dir, &marks, 1, verify::OpenMode::AfterKill);
        if report
            .lines
            .iter()
            .any(|line| line == "storage.open=tail-repaired")
        {
            repaired_cycles += 1;
        }
        let acked: u64 = marks.values().map(|m| m.acked).sum();
        let summary = report
            .lines
            .iter()
            .filter(|l| l.starts_with("storage.open") || l.starts_with("recovery."))
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        println!(
            "cycle={cycle} kill_after_ms={delay} early_exit=false kill_confirmed=true acked_total={acked} {summary}",
        );
        if !report.failures.is_empty() {
            for failure in &report.failures {
                println!("FAIL {failure}");
            }
            println!("verdict=FAIL");
            return Ok(false);
        }
        if !has_ack_progress(previous_acked, acked) {
            eprintln!(
                "FAIL: no acknowledged progress in cycle {cycle} (before={previous_acked}, after={acked})"
            );
            println!("verdict=FAIL");
            return Ok(false);
        }
        previous_acked = acked;
    }
    println!("repaired_cycles={repaired_cycles}");
    println!("verdict=PASS");
    Ok(true)
}

fn has_ack_progress(previous: u64, current: u64) -> bool {
    current > previous
}
fn kill_succeeded(result: std::io::Result<()>, on_failure: impl FnOnce()) -> bool {
    match result {
        Ok(()) => true,
        Err(error) => {
            eprintln!("FAIL: failed to kill child: {error}");
            on_failure();
            println!("verdict=FAIL");
            false
        }
    }
}
// A successful kill request can race with the child exiting by itself.
fn was_killed(status: ExitStatus) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        const SIGKILL: i32 = 9;
        status.signal() == Some(SIGKILL)
    }
    #[cfg(windows)]
    {
        // Rust's Windows Child::kill uses TerminateProcess with code 1.
        // The run subcommand exits with 0 on completion or 2 on a handled error.
        status.code() == Some(1)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = status;
        false
    }
}

fn cleanup_child(child: &mut Child) {
    // Retry the real kill before waiting so an unbounded writer cannot block cleanup.
    match child.kill().and_then(|()| child.wait()) {
        Ok(status) => eprintln!("child reaped after failure: {status}"),
        Err(error) => eprintln!(
            "could not reap child after failure (pid {}): {error}",
            child.id()
        ),
    }
}

// These hooks are compiled only for deterministic subprocess integration tests.
#[cfg(feature = "test-hooks")]
fn wait_for_test_child(child: &mut Child) -> Fallible<()> {
    if let Some(marker) = std::env::var_os("PINPOWER_TEST_STALL") {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !Path::new(&marker).exists() {
            match child.try_wait() {
                Ok(Some(_)) => return Err("test child exited before readiness".into()),
                Err(error) => {
                    cleanup_child(child);
                    return Err(error.into());
                }
                Ok(None) => {}
            }
            if Instant::now() >= deadline {
                cleanup_child(child);
                return Err("test child readiness timed out".into());
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
    Ok(())
}
fn kill_child(child: &mut Child) -> std::io::Result<()> {
    #[cfg(feature = "test-hooks")]
    if std::env::var_os("PINPOWER_TEST_KILL_ERROR").is_some() {
        return Err(std::io::Error::other("injected kill failure"));
    }
    child.kill()
}

#[cfg(test)]
mod kill_cycle_tests {
    use super::{has_ack_progress, kill_succeeded, was_killed};

    #[cfg(unix)]
    #[test]
    fn kill_verdict_requires_sigkill() {
        use std::os::unix::process::ExitStatusExt;
        use std::process::ExitStatus;

        assert!(!was_killed(ExitStatus::from_raw(0)));
        assert!(!was_killed(ExitStatus::from_raw(2 << 8)));
        assert!(!was_killed(ExitStatus::from_raw(15)));
        assert!(was_killed(ExitStatus::from_raw(9)));
    }

    #[cfg(windows)]
    #[test]
    fn kill_verdict_rejects_natural_run_exit_codes() {
        use std::os::windows::process::ExitStatusExt;
        use std::process::ExitStatus;

        for code in [0, 2, 101] {
            assert!(!was_killed(ExitStatus::from_raw(code)));
        }
        assert!(was_killed(ExitStatus::from_raw(1)));
    }

    #[test]
    fn zero_or_stalled_ack_is_failure() {
        assert!(!has_ack_progress(0, 0));
        assert!(!has_ack_progress(5, 5));
        assert!(!has_ack_progress(5, 4));
        assert!(has_ack_progress(5, 6));
    }
    #[test]
    fn kill_error_is_failure_and_runs_diagnostics() {
        let called = std::cell::Cell::new(false);
        let result = kill_succeeded(Err(std::io::Error::other("injected")), || called.set(true));
        assert!(!result);
        assert!(called.get());
    }
    #[test]
    fn successful_kill_skips_diagnostics() {
        let called = std::cell::Cell::new(false);
        assert!(kill_succeeded(Ok(()), || called.set(true)));
        assert!(!called.get());
    }
}
