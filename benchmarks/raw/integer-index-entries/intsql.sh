# usage: intsql.sh <rounds>; new build against SQLite, alternating order, 100k rows, 16 MiB cache.
cd "$(dirname "$0")" || exit 1; mkdir -p sq "$PINBENCH_WORK_DIR"; C="--rows 100000 --ops 20000 --trials 3 --update-ops 1 --insert-batches 1 --cache-mib 16"
for r in $(seq 1 $1); do o="pin sql"; [ $((r%2)) = 0 ] && o="sql pin"
 for e in $o; do
  if [ $e = pin ]; then bin/inew $C --key-format 2 --row-format 3 --wal 2 > sq/100000-16-pin-$r.csv 2> sq/100000-16-pin-$r.log
  else ~/rd/bin/sql $C --checkpoint-frames 8168 > sq/100000-16-sql-$r.csv 2> sq/100000-16-sql-$r.log; fi || { echo "FAIL $e $r"; exit 1; }
 done; done; echo SQ_DONE
