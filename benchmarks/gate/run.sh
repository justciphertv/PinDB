#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 Hive Foundry LLC
#
# Release-gate run (docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md): every matched PinDB/SQLite pair
# in alternating order, then one scoreboard. Linux; benchmarks/gate/run.ps1 is the Windows twin.
#
# Usage: benchmarks/gate/run.sh <empty output directory> [rounds]   (default 4 rounds)
#
# Environment:
#   SQLITE_AMALGAMATION  directory with sqlite3.c and sqlite3.h. The gate's target is SQLite
#                        3.55.0. Without it the system libsqlite3 is used and every row is
#                        reported Provisional.
#   PINBENCH_WORK_DIR    existing directory on the measured device (default <out>/scratch). The
#                        run works in a new subdirectory of it and removes only that.
#   GATE_ROWS            idxbench fixture sizes (default "100000 1000000").
#   GATE_THREADS         concbench thread counts (default 1,4,8,16).
#   GATE_PINDB_FORMATS   PinDB format flags (default "--key-format 2 --row-format 3 --leaf-format 2 --wal 2").
#   GATE_QUICK=1         small operation counts, to check the script itself; never a result.
#
# Every step stops the run on failure. Raw CSVs, logs and env.txt stay in <out>; scoreboard.md is
# written by benchmarks/gate/summary.py.
set -euo pipefail

out=${1:?usage: run.sh <empty output directory> [rounds]}
rounds=${2:-4}
repo=$(cd "$(dirname "$0")/../.." && pwd)
mkdir -p "$out"
out=$(cd "$out" && pwd)
if [ -n "$(ls -A "$out")" ]; then echo "error: $out is not empty" >&2; exit 1; fi
work_root=${PINBENCH_WORK_DIR:-$out/scratch}
mkdir -p "$work_root" "$out/bin"
work_root=$(cd "$work_root" && pwd)
export PINBENCH_WORK_DIR="$work_root/gate-$(date +%Y%m%d-%H%M%S)-$$"
mkdir "$PINBENCH_WORK_DIR"

rows_list=${GATE_ROWS:-100000 1000000}
threads=${GATE_THREADS:-1,4,8,16}
formats=${GATE_PINDB_FORMATS:---key-format 2 --row-format 3 --leaf-format 2 --wal 2}
if [ "${GATE_QUICK:-0}" = 1 ]; then
  idx_flags="--ops 300 --trials 1 --update-ops 30 --insert-batches 4 --cache-mib 16"
  sql_flags="--ops 300 --trials 1 --update-ops 30 --cache-mib 16"
  conc_flags="--read-ops 2000 --update-ops 40 --startup-trials 3"
else
  # As benchmarks/raw/linux-matched, with the longer update and insert counts of the later
  # SQLite reruns so p99 is not the maximum.
  idx_flags="--ops 3000 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16"
  sql_flags="--ops 3000 --trials 3 --update-ops 300 --cache-mib 16"
  conc_flags="--read-ops 20000 --update-ops 200 --startup-trials 9"
fi

# The machine record. Read it before trusting any row.
{
  echo "date_utc=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
  echo "commit=$(git -C "$repo" rev-parse --short HEAD)$(git -C "$repo" diff --quiet || echo -dirty)"
  echo "uname=$(uname -srm)"
  echo "cpu=$(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2- | sed 's/^ *//')"
  echo "cpus_online=$(nproc)"
  echo "mem_kib=$(awk '/MemTotal/ {print $2}' /proc/meminfo)"
  echo "work_dir=$PINBENCH_WORK_DIR"
  echo "work_fs=$(df -PT "$PINBENCH_WORK_DIR" | awk 'NR==2 {print $2" on "$1}')"
  echo "work_free_pct=$(df -P "$PINBENCH_WORK_DIR" | awk 'NR==2 {gsub("%","",$5); print 100-$5}')"
  dev=$(df -P "$PINBENCH_WORK_DIR" | awk 'NR==2 {print $1}' | sed 's|/dev/||; s|[0-9]*$||; s|p$||')
  model=$(cat /sys/block/"$dev"/device/model 2>/dev/null | xargs || true)
  echo "device=$dev model=${model:-unknown}"
  echo "write_cache=$(cat /sys/block/"$dev"/queue/write_cache 2>/dev/null || echo unknown)"
  echo "rustc=$(rustc --version)"
  echo "gcc=$(gcc --version | head -1)"
  echo "sqlite_source=${SQLITE_AMALGAMATION:-system}"
  echo "rounds=$rounds"
  echo "idx_rows=$rows_list"
  echo "threads=$threads"
  echo "quick=${GATE_QUICK:-0}"
  echo "pindb_formats=$formats"
} > "$out/env.txt"

# Builds.
(cd "$repo" && cargo build --locked --profile latency -p pinsql \
  --example idxbench --example sqlbench --example concbench) > "$out/build.log" 2>&1 \
  || { tail -20 "$out/build.log"; exit 1; }
for b in idxbench sqlbench concbench; do cp "$repo/target/latency/examples/$b" "$out/bin/pindb-$b"; done
if [ -n "${SQLITE_AMALGAMATION:-}" ]; then
  sqlite_src=(-DPINBENCH_SQLITE_AMALGAMATION -DSQLITE_THREADSAFE=2 -I"$SQLITE_AMALGAMATION" \
    "$SQLITE_AMALGAMATION/sqlite3.c" -ldl -lm)
else
  sqlite_src=(-lsqlite3)
fi
for b in idxbench sqlbench concbench; do
  gcc -O2 -std=c17 -Wall -Wextra -Werror "$repo/benchmarks/sqlite-$b.c" "${sqlite_src[@]}" \
    -lpthread -o "$out/bin/sqlite-$b" >> "$out/build.log" 2>&1 || { tail -20 "$out/build.log"; exit 1; }
done
run() { # engine bench label round args...
  local engine=$1 bench=$2 label=$3 round=$4; shift 4
  "$out/bin/$engine-$bench" "$@" > "$out/$engine-$label-r$round.csv" 2> "$out/$engine-$label-r$round.log" \
    || { echo "FAIL $engine $label round $round" >&2; tail -5 "$out/$engine-$label-r$round.log" >&2; exit 1; }
}

started=$SECONDS
for round in $(seq 1 "$rounds"); do
  if [ $((round % 2)) = 1 ]; then order="pindb sqlite"; else order="sqlite pindb"; fi
  for engine in $order; do
    for rows in $rows_list; do
      if [ "$engine" = pindb ]; then
        # shellcheck disable=SC2086
        run pindb idxbench "idx-$rows" "$round" --rows "$rows" $idx_flags $formats
      else
        # shellcheck disable=SC2086
        run sqlite idxbench "idx-$rows" "$round" --rows "$rows" $idx_flags --checkpoint-frames 8168
      fi
    done
    # shellcheck disable=SC2086
    run "$engine" sqlbench sql "$round" --rows 100000 $sql_flags
    if [ "$engine" = pindb ]; then
      # shellcheck disable=SC2086
      run pindb concbench conc "$round" --rows 100000 --threads "$threads" $conc_flags --cache-mib 16 \
        $formats
    else
      # shellcheck disable=SC2086
      run sqlite concbench conc "$round" --rows 100000 --threads "$threads" $conc_flags --cache-mib 16 \
        --checkpoint-frames 8168
    fi
  done
  echo "round $round done after $((SECONDS - started)) s"
done
# Only the subdirectory this run made, never the directory it was given.
case "$PINBENCH_WORK_DIR" in "$work_root"/gate-*) rm -rf -- "$PINBENCH_WORK_DIR" ;; esac
python3 "$repo/benchmarks/gate/summary.py" "$out" > "$out/scoreboard.md"
echo "wrote $out/scoreboard.md"
