#!/usr/bin/env bash
# Run from the dedicated worktree. Requires the verified SQLite amalgamation and release builds.
set -euo pipefail
E=D:/pindb-build/codex-engine
R=${CODEX_RAW_DIR:-benchmarks/raw/codex-engine-39d9b59}
export PINBENCH_WORK_DIR=${CODEX_DB_DIR:-$E/db} TMP=$E/tmp TEMP=$E/tmp
mkdir -p "$PINBENCH_WORK_DIR" "$R"
volume=${CODEX_VOLUME:-/d}
args=(--rows 1000000 --cache-mib 16 --trials 3 --ops 10000 --update-ops 50 --insert-batches 3)
run() {
  local tag=$1 engine=$2
  local free
  free=$(df -k "$volume" | awk 'NR==2 {print $4}')
  test "${free:-0}" -gt 10485760
  printf '%s start %s %s free_kib=%s\n' "$(date -Iseconds)" "$tag" "$engine" "$free" >> "$R/baseline-order.log"
  local rc=0
  if [[ $engine == pindb ]]; then
    "$E/target/release/examples/idxbench.exe" "${args[@]}" --key-format 1 --wal 1 > "$R/$tag-$engine.csv" 2> "$R/$tag-$engine.stderr" || rc=$?
  else
    "$E/sqlite-idxbench.exe" "${args[@]}" > "$R/$tag-$engine.csv" 2> "$R/$tag-$engine.stderr" || rc=$?
  fi
  printf '%s finish %s %s rc=%s\n' "$(date -Iseconds)" "$tag" "$engine" "$rc" >> "$R/baseline-order.log"
  return "$rc"
}
{
  date -Iseconds
  git rev-parse HEAD
  git status --porcelain --untracked-files=no
  df -h /c /d
  rustc -Vv
  gcc --version
  powershell.exe -NoProfile -Command 'Get-Partition -DriveLetter C,D | Select-Object DriveLetter,DiskNumber | Format-Table; Get-Disk | Select-Object Number,FriendlyName,BusType | Format-Table; Get-Process | Where-Object ProcessName -Match "bench|cargo|rustc|wpr|xperf" | Select-Object Id,ProcessName | Format-Table'
} > "$R/windows-environment.txt" 2>&1
run r1 pindb
run r1 sqlite
run r2 sqlite
run r2 pindb
rg -q '^# sqlite=3\.55\.0 ' "$R/r1-sqlite.csv"
rg -q '^# sqlite=3\.55\.0 ' "$R/r2-sqlite.csv"
df -h /c /d > "$R/baseline-free-after.txt"
