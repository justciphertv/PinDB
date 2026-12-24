#!/bin/bash
cd /home/claude/rr1m; export PINBENCH_WORK_DIR=/home/claude/benchwork
F="--ops 3000 --trials 3 --update-ops 30 --insert-batches 4 --cache-mib 16"
for r in 1 2 3 4; do for rows in 1000000 100000; do
  for who in base new; do ./bin/$who-idxbench --rows $rows $F --key-format 2 --row-format 3 --wal 2 > $who-idx-$rows-r$r.csv 2> $who-idx-$rows-r$r.log; done
  ./bin/sqlite-idxbench --rows $rows $F --checkpoint-frames 8168 > sqlite-idx-$rows-r$r.csv 2> sqlite-idx-$rows-r$r.log
done; done
echo done > DONE
