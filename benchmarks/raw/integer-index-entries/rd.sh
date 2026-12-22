# usage: rd.sh <rounds> <rows> <ops>; matched read comparison, alternating engine order, 16 MiB cache.
# Expects bin/idx, bin/sql and PINBENCH_WORK_DIR.
cd "$(dirname "$0")" || exit 1; mkdir -p m "$PINBENCH_WORK_DIR"; n=$1 rows=$2 ops=$3
C="--rows $rows --ops $ops --trials 3 --update-ops 1 --insert-batches 1 --cache-mib 16"
for r in $(seq 1 $n); do
 o="pin sql"; [ $((r%2)) = 0 ] && o="sql pin"
 for e in $o; do
  if [ $e = pin ]; then bin/idx $C --key-format 2 --row-format 3 --wal 2 > m/$rows-$e-$r.csv 2> m/$rows-$e-$r.log
  else bin/sql $C --checkpoint-frames 8168 > m/$rows-$e-$r.csv 2> m/$rows-$e-$r.log; fi || { echo "FAIL $rows $e $r"; exit 1; }
 done; echo "round $rows $r $(date +%T)"
done
