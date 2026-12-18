#!/bin/bash
# Paired WAL v1 vs v2 idxbench, 100k rows, NVMe (C:), alternating order. Same binary.
E=D:/pindb-build/evidence/p136c/idx
W='C:\Users\ciphe\AppData\Local\Temp\pindb-idx136c'
free_gb() { df -BG /c | awk 'NR==2{gsub("G","",$4); print $4}'; }
for r in 1 2 3; do
  if [ $r = 2 ]; then order="2 1"; else order="1 2"; fi
  for w in $order; do
    [ "$(free_gb)" -lt 6 ] && { echo "ABORT low space $(free_gb)G"; exit 1; }
    mkdir -p "$W"
    echo "round $r wal $w start free=$(free_gb)G"
    PINBENCH_WORK_DIR="$W" $E/idxbench-v2.exe --rows 100000 --trials 3 --ops 5000 --update-ops 50 --insert-batches 3 --wal $w > $E/r$r-wal$w.csv 2> $E/r$r-wal$w.trials.csv || { echo "FAIL r$r w$w"; exit 1; }
    rm -rf "/c/Users/ciphe/AppData/Local/Temp/pindb-idx136c"
  done
done
echo ABDONE
