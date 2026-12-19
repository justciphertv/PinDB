#!/usr/bin/env bash
set -euo pipefail
. "$HOME/.cargo/env"
cd "$HOME/$1"
out=$PWD/results
mkdir "$out" source tmp
sha256sum source.tar.gz > "$out/source-sha256.txt"
tar -xzf source.tar.gz -C source
export TMPDIR=$PWD/tmp
cd source
status=0
run() {
  local label=$1 rc=0
  shift
  printf '%s %s\n' "$label" "$*" >> "$out/commands.txt"
  "$@" > "$out/$label.log" 2>&1 || rc=$?
  printf '%s rc=%s\n' "$label" "$rc" >> "$out/status.txt"
  if [[ $rc != 0 ]]; then status=1; fi
}
printf 'committed archive: %s\n' "$2" > "$out/status.txt"
run environment bash -c 'uname -srmo; rustc -Vv; cargo -V; df -h .'
run fmt cargo fmt --all -- --check
run clippy cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
run default cargo test --locked --workspace --all-targets --no-fail-fast
run kf1-direct-feature cargo test --locked --workspace --all-targets --no-fail-fast --features pincore/fuzzing,pincore/force-portable-crc32c,pincore/windows-direct-journal,pincore/staging-profile,pinpower/windows-direct-journal
run kf2 cargo test --locked --workspace --all-targets --no-fail-fast --features pincore/test-key-format-2
run all-features cargo test --locked --workspace --all-targets --no-fail-fast --all-features
run doctests cargo test --locked --workspace --doc --no-fail-fast
run recovery cargo test --locked -p pincore --lib crash_matrix
run snapshots cargo test --locked -p pincore --lib unlocked_load
printf 'finished linux status=%s\n' "$status" >> "$out/status.txt"
exit "$status"
