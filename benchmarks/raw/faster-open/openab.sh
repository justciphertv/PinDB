#!/bin/bash
# usage: openab.sh rounds bin1 bin2 ...   prints p50 of startup rows per binary per round
rounds=$1; shift
export PINBENCH_WORK_DIR=/home/claude/gate-work
for r in $(seq 1 $rounds); do
  for b in "$@"; do
    extra="--key-format 2 --row-format 3 --wal 2"
    case "$b" in *sqlite*) extra="";; esac
    out=$("$b" --rows 100000 --threads 1 --read-ops 1 --update-ops 1 --startup-trials ${TRIALS:-25} --cache-mib 16 $extra 2>/dev/null | grep "^startup_" | awk -F, '{printf "%s=%.1f ", $1, $5/1000}')
    echo "r$r $(basename $(dirname $(dirname $b)))/$(basename $b) $out"
  done
done
