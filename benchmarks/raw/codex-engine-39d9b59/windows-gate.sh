#!/usr/bin/env bash
# Matrix from gate-wt.sh. Preserve full stdout/stderr and distinguish test launch failures.
set -euo pipefail
E=D:/pindb-build/codex-engine
R=benchmarks/raw/codex-engine-39d9b59/qualification
export CARGO_TARGET_DIR=$E/target
export TMP=${CODEX_TEST_TMP:-$E/tmp} TEMP=${CODEX_TEST_TMP:-$E/tmp}
mkdir -p "$R" "$TMP"
status=0
run() {
  local label=$1 rc=0
  shift
  printf '%s %s\n' "$label" "$*" >> "$R/commands.txt"
  "$@" > "$R/$label.log" 2>&1 || rc=$?
  printf '%s rc=%s\n' "$label" "$rc" >> "$R/status.txt"
  if [[ $rc != 0 ]]; then status=1; fi
}
base=39d9b59e447488be8a33ae32f2c92f34afd14cbe
[[ $(git rev-parse HEAD) == "$base" ]]
git diff --quiet HEAD -- crates Cargo.toml Cargo.lock
printf 'tested production tree: %s\n' "$base" > "$R/status.txt"
run fmt cargo fmt --all -- --check
run clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
run default cargo test --locked --workspace --all-targets --no-fail-fast
run kf1-direct cargo test --locked --workspace --all-targets --no-fail-fast --features pincore/fuzzing,pincore/force-portable-crc32c,pincore/windows-direct-journal,pincore/staging-profile,pinpower/windows-direct-journal
run kf2 cargo test --locked --workspace --all-targets --no-fail-fast --features pincore/test-key-format-2
run all-features cargo test --locked --workspace --all-targets --no-fail-fast --all-features
run doctests cargo test --locked --workspace --doc --no-fail-fast
run recovery cargo test --locked -p pincore --lib crash_matrix
run snapshots cargo test --locked -p pincore --lib unlocked_load
run differential-build cargo build --locked --release -p pinsql --example sqldiff
for profile in base indexed; do
  for seed in 1 2 3 4 5; do
    case_dir=$E/sqldiff/$profile-$seed
    mkdir -p "$case_dir/work"
    run "sqldiff-$profile-$seed-generate" "$CARGO_TARGET_DIR/release/examples/sqldiff.exe" --seed "$seed" --count 3000 --out "$case_dir" --work "$case_dir/work" --profile "$profile"
    args=()
    if [[ $profile == indexed ]]; then args=(--unordered); fi
    run "sqldiff-$profile-$seed" python3 -I benchmarks/sqldiff.py --script "$case_dir/seed-$seed.sql" --pinsql "$case_dir/seed-$seed.pinsql.txt" "${args[@]}"
  done
done
run sqlite-diff-reference python3 -I -c 'import sqlite3,sys; print(sys.version); print(sqlite3.sqlite_version)'
git diff --quiet HEAD -- crates Cargo.toml Cargo.lock
printf 'finished windows status=%s\n' "$status" >> "$R/status.txt"
exit "$status"
