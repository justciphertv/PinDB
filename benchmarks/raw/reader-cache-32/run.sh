#!/bin/bash
cd /home/claude/rc32; export PINBENCH_WORK_DIR=/home/claude/benchwork
F="--rows 100000 --threads 1,4,8,16 --read-ops 20000 --update-ops 200 --startup-trials 3 --cache-mib 16"
for r in 1 2 3 4; do
  for who in base new; do ./bin/$who-concbench $F --key-format 2 --row-format 3 --wal 2 > $who-conc-r$r.csv 2> $who-conc-r$r.log; done
  ./bin/sqlite-concbench $F > sqlite-conc-r$r.csv 2> sqlite-conc-r$r.log
done
for rows in 100000 1000000; do for r in 1 2; do for who in base new; do
  ./bin/$who-idxbench --rows $rows --ops 3000 --trials 3 --update-ops 30 --insert-batches 4 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > $who-idx-$rows-r$r.csv 2> $who-idx-$rows-r$r.log
done; done; done
echo done > DONE
