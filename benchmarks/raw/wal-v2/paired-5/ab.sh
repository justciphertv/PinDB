#!/bin/bash
# Phase 13.6C: PinDB WAL v1, PinDB WAL v2 and SQLite 3.55.0, 100k rows, NVMe (C:), 5 rounds,
# order rotated each round. Same PinDB binary for v1 and v2.
E=D:/pindb-build/evidence/p136c/ab5
W='C:\Users\ciphe\AppData\Local\Temp\pindb-ab136c'
U=/c/Users/ciphe/AppData/Local/Temp/pindb-ab136c
free_gb() { df -BG /c | awk 'NR==2{gsub("G","",$4); print $4}'; }
orders=("v1 v2 sq" "v2 sq v1" "sq v1 v2" "v1 sq v2" "v2 v1 sq")
for r in 1 2 3 4 5; do
  for b in ${orders[$((r-1))]}; do
    [ "$(free_gb)" -lt 6 ] && { echo "ABORT low space $(free_gb)G"; exit 1; }
    mkdir -p "$W"; echo "round $r $b free=$(free_gb)G $(date +%T)"
    args="--rows 100000 --trials 3 --ops 5000 --update-ops 50 --insert-batches 4"
    case $b in
      v1) PINBENCH_WORK_DIR="$W" $E/idxbench.exe $args --wal 1 > $E/r$r-$b.csv 2> $E/r$r-$b.trials.csv ;;
      v2) PINBENCH_WORK_DIR="$W" $E/idxbench.exe $args --wal 2 > $E/r$r-$b.csv 2> $E/r$r-$b.trials.csv ;;
      sq) PINBENCH_WORK_DIR="$W" $E/sqlite-idxbench.exe $args > $E/r$r-$b.csv 2> $E/r$r-$b.trials.csv ;;
    esac || { echo "FAIL r$r $b"; exit 1; }
    rm -rf "${U:?}"
  done
done
echo ABDONE
