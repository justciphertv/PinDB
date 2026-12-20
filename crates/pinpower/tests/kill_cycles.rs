use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
fn scratch() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "pinpower-test-{}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir(&p).unwrap();
    p
}
fn run(root: &Path, ledger: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pinpower"))
        .arg("kill-cycles")
        .arg("--db")
        .arg(root.join("db"))
        .arg("--ledger")
        .arg(ledger)
        .args(extra)
        .output()
        .unwrap()
}
#[test]
fn rejects_invalid_controls_before_setup() {
    for (flag, value) in [("--wal", "invalid"), ("--cycles", "0"), ("--writers", "0")] {
        let root = scratch();
        let output = run(&root, &root.join("ledger"), &[flag, value]);
        assert!(!output.status.success(), "{output:?}");
        assert!(!root.join("db").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
#[test]
fn early_child_exit_is_failure() {
    let root = scratch();
    let output = run(
        &root,
        &root.join("missing").join("ledger"),
        &["--cycles", "1", "--min-ms", "2000", "--max-ms", "2001"],
    );
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("verdict=FAIL"),
        "{output:?}"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("child exited before kill"),
        "{output:?}"
    );
    fs::remove_dir_all(root).unwrap();
}
// Opt-in subprocess regressions: cargo test -p pinpower --features test-hooks --test kill_cycles
// The kill error is simulated; the test hook reaps the real child after diagnostics.
#[cfg(feature = "test-hooks")]
fn run_hooked(root: &Path, kill_error: bool) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_pinpower"));
    c.arg("kill-cycles")
        .arg("--db")
        .arg(root.join("db"))
        .arg("--ledger")
        .arg(root.join("ledger"))
        .args([
            "--cycles",
            "1",
            "--writers",
            "1",
            "--min-ms",
            "0",
            "--max-ms",
            "1",
        ])
        .env("PINPOWER_TEST_STALL", root.join("ready"));
    if kill_error {
        c.env("PINPOWER_TEST_KILL_ERROR", "1");
    }
    c.output().unwrap()
}
#[cfg(feature = "test-hooks")]
fn assert_failure(o: &Output) {
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("verdict=FAIL"), "{o:?}");
    assert!(!out.contains("verdict=PASS"), "{o:?}");
}
#[cfg(feature = "test-hooks")]
#[test]
fn zero_ack_is_failure_end_to_end() {
    let root = scratch();
    let o = run_hooked(&root, false);
    assert_failure(&o);
    assert!(root.join("ready").exists());
    assert!(
        String::from_utf8_lossy(&o.stderr)
            .contains("no acknowledged progress in cycle 1 (before=0, after=0)"),
        "{o:?}"
    );
    fs::remove_dir_all(root).unwrap();
}
#[cfg(feature = "test-hooks")]
#[test]
fn injected_kill_error_is_failure_end_to_end() {
    let root = scratch();
    let o = run_hooked(&root, true);
    assert_failure(&o);
    assert!(root.join("ready").exists());
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("failed to kill child: injected kill failure"),
        "{o:?}"
    );
    assert!(err.contains("child may still be running"), "{o:?}");
    fs::remove_dir_all(root).unwrap();
}
#[cfg(feature = "test-hooks")]
#[test]
fn stalled_ack_is_failure_end_to_end() {
    let root = scratch();
    let exe = env!("CARGO_BIN_EXE_pinpower");
    let init = Command::new(exe)
        .args(["init", "--db"])
        .arg(root.join("db"))
        .output()
        .unwrap();
    assert!(init.status.success(), "{init:?}");
    let seed = Command::new(exe)
        .args(["run", "--db"])
        .arg(root.join("db"))
        .arg("--ledger")
        .arg(root.join("ledger"))
        .args(["--allow-same-device", "--writers", "1", "--seconds", "2"])
        .output()
        .unwrap();
    assert!(seed.status.success(), "{seed:?}");
    let o = run_hooked(&root, false);
    assert_failure(&o);
    assert!(root.join("ready").exists());
    let err = String::from_utf8_lossy(&o.stderr);
    let before: u64 = err
        .split("before=")
        .nth(1)
        .expect("missing progress diagnostic")
        .split(',')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    assert!(before > 0, "{o:?}");
    assert!(
        err.contains(&format!(
            "no acknowledged progress in cycle 1 (before={before}, after={before})"
        )),
        "{o:?}"
    );
    fs::remove_dir_all(root).unwrap();
}
