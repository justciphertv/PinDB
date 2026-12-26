use std::{env, process::Command};
// Builds the SQLite amalgamation named by SQLITE_AMALGAMATION with the flags of benchmarks/gate/run.sh.
fn main() {
    let src = env::var("SQLITE_AMALGAMATION").expect("SQLITE_AMALGAMATION");
    let out = env::var("OUT_DIR").unwrap();
    let ok = |c: &mut Command| assert!(c.status().unwrap().success());
    ok(Command::new("gcc").args(["-O2", "-DSQLITE_THREADSAFE=2", "-c"])
        .arg(format!("{src}/sqlite3.c")).arg("-o").arg(format!("{out}/sqlite3.o")));
    ok(Command::new("ar").arg("rcs").arg(format!("{out}/libsqlite3bench.a")).arg(format!("{out}/sqlite3.o")));
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-lib=static=sqlite3bench");
    println!("cargo:rustc-link-lib=m");
    println!("cargo:rerun-if-env-changed=SQLITE_AMALGAMATION");
}
