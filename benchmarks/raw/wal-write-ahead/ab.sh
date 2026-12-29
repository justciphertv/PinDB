#!/bin/bash
# rounds out
R=$1; OUT=$2; : > $OUT
export PINBENCH_WORK_DIR=/home/claude/gate-work; mkdir -p $PINBENCH_WORK_DIR
F="--rows 100000 --ops 3000 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16"
P="--key-format 2 --row-format 3 --wal 2"
SQ=/home/claude/gate-9aadfd1-run1/bin/sqlite-idxbench
for r in $(seq 1 $R); do
  case $((r % 3)) in 1) o="base ahead sq";; 2) o="sq base ahead";; 0) o="ahead sq base";; esac
  [ $((r % 2)) = 0 ] && o=$(echo $o | awk '{print $3" "$2" "$1}')
  for e in $o; do
    if [ $e = sq ]; then $SQ $F --checkpoint-frames 8168 > /tmp/ab.csv 2>/dev/null
    else /home/claude/wsc/$e $F $P > /tmp/ab.csv 2>/dev/null; fi
    grep -E "_prepared" /tmp/ab.csv | awk -F, -v r=$r -v e=$e '{print r, e, $1, $5, $7}' >> $OUT
  done
done
