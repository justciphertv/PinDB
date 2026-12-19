#!/usr/bin/env bash
set -euo pipefail
E=D:/pindb-build/codex-engine
R=${CODEX_RAW_DIR:-benchmarks/raw/codex-engine-39d9b59}
export CARGO_TARGET_DIR=$E/target TMP=$E/tmp TEMP=$E/tmp
export PINBENCH_WORK_DIR=${CODEX_DB_DIR:-$E/db}
volume=${CODEX_VOLUME:-/d}
mkdir -p "$PINBENCH_WORK_DIR" "$R"
run() {
  local label=$1
  shift
  test "$(df -k "$volume" | awk 'NR==2 {print $4}')" -gt 10485760
  printf '%s %s %s\n' "$(date -Iseconds)" "$label" "$*" >> "$R/profile-order.log"
  local status=0
  "$@" > "$R/$label.stdout" 2> "$R/$label.stderr" || status=$?
  printf '%s %s rc=%s\n' "$(date -Iseconds)" "$label" "$status" >> "$R/profile-order.log"
  return "$status"
}
case ${1:?select miss, lookup, cache or startup} in
  miss) run miss-cost cargo test --locked --release -p pincore --lib miss_cost -- --ignored --nocapture ;;
  lookup) run lookup-1m env PINPROFILE_ROWS=1000000 PINPROFILE_CACHE_MIB=16 PINPROFILE_TRIALS=3 PINPROFILE_STAGE=sql_unique "$E/target/release/pinprofile.exe" lookup ;;
  cache) run pinbench-build cargo build --locked --release -p pincore --example pinbench
    args=(--wal --borrowed --reads-only --cold-engine-cache --rows 1000000 --trials 1 --seed-batch-rows 8192 --cache-mib 16)
    for workers in ${CODEX_WORKERS:-1 16}; do
      for order in ab ba; do
        if [[ $order == ab ]]; then policies=(direct associative); else policies=(associative direct); fi
        for policy in "${policies[@]}"; do
          extra=()
          if [[ $policy == associative ]]; then extra=(--cache-associative); fi
          run "pool-w$workers-$order-$policy" "$E/target/release/examples/pinbench.exe" "${args[@]}" --readers "$workers" "${extra[@]}"
        done
      done
    done ;;
  startup) run startup env PINPROFILE_SIZES=10000,1000000 PINPROFILE_TRIALS=3 PINPROFILE_DIRTY_COMMITS=20 "$E/target/release/pinprofile.exe" startup ;;
  *) exit 2 ;;
esac
