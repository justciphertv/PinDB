#!/bin/bash
cd /home/claude/rc32/sweep; export PINBENCH_WORK_DIR=/home/claude/benchwork
for r in 1 2 3; do for p in 256 64 32; do
  RCP=$p /home/claude/ib-rcp --rows 100000 --ops 3000 --trials 3 --update-ops 3 --insert-batches 1 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > idx-$p-r$r.csv 2>/dev/null
done; done
for r in 1 2; do for p in 64 32; do
  RCP=$p /home/claude/cb-rcp --rows 100000 --threads 1,4,8,16 --read-ops 20000 --update-ops 200 --startup-trials 1 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > conc-$p-r$r.csv 2>/dev/null
done; done
echo done > DONE
