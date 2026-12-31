#!/bin/bash
cd /home/claude/pr6
B=/home/claude/idxbench-compact
S=/home/claude/bench43/sqlite-idxbench
for r in 1 2 3 4 5 6; do
 for rows in 1000000 100000; do
  if [ $((r % 2)) = 1 ]; then order="1 2 s"; else order="s 2 1"; fi
  for e in $order; do
   rm -rf work; mkdir -p work
   if [ $e = s ]; then
     PINBENCH_WORK_DIR=/home/claude/pr6/work LD_PRELOAD=/home/claude/bench43/nosync.so $S --rows $rows --ops 3000 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16 --checkpoint-frames 8168 > n$rows-s-r$r.csv 2> n$rows-s-r$r.log
   else
     PINBENCH_WORK_DIR=/home/claude/pr6/work LD_PRELOAD=/home/claude/bench43/nosync.so $B --rows $rows --ops 3000 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 --leaf-format $e > n$rows-l$e-r$r.csv 2> n$rows-l$e-r$r.log
   fi
  done
 done
done
touch DONE
