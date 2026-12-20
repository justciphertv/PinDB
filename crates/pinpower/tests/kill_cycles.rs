use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};
fn scratch() -> PathBuf {
    let p = std::env::temp_dir().join(format!(
        "pinpower-test-{}-{}",
        std::process::id(),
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
