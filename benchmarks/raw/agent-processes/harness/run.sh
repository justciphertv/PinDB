#!/usr/bin/env bash
# Usage: run.sh <binary> <empty work dir> <out dir> <rounds>. One arm at a time, order rotated and, in even rounds, reversed.
set -euo pipefail
bin=$1 work=$2 out=$3 rounds=$4
arms=(sqlite-direct sqlite-service pindb-service pindb-defaults sqlite-naive)
{ date -u +%FT%TZ; uname -srm; grep -m1 'model name' /proc/cpuinfo; echo "cpus=$(nproc)"; df -PT "$work" | tail -1
  echo "sqlite=$($bin version)"; echo "pindb=$(git -C "$(dirname "$0")" rev-parse HEAD)"; rustc --version; gcc --version | head -1; } > "$out/env.txt"
echo "round,arm,cell,agents,writes,writes_per_s,w_p50_ms,w_p99_ms,w_p999_ms,w_max_ms,reads,r_p50_ms,r_p99_ms,bulk,bulk_p50_ms,bulk_max_ms,retries,refused,min_agent,max_agent" > "$out/results.csv"
for r in $(seq 1 "$rounds"); do
  order=(); for k in 0 1 2 3 4; do order+=("${arms[$(((k + r / 2) % 5))]}"); done
  if [ $((r % 2)) = 0 ]; then order=("${order[4]}" "${order[3]}" "${order[2]}" "${order[1]}" "${order[0]}"); fi
  echo "round $r: ${order[*]}" >> "$out/log.txt"
  for a in "${order[@]}"; do
    "$bin" run "$work" "$r" "$a" 100 >> "$out/results.csv" 2>> "$out/log.txt" || { echo "FAIL $r $a" >> "$out/log.txt"; exit 1; }
    rm -rf "${work:?}/$a-$r"; sync; sleep 2
  done
done
echo done >> "$out/log.txt"
