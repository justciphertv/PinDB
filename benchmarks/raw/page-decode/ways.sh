# usage: ways.sh <out> <rounds> <rows> <ops> <cache MiB>...; direct, four-way and SQLite, rotated order.
cd "$(dirname "$0")" || exit 1; O=$1 n=$2 rows=$3 ops=$4; shift 4; mkdir -p $O
P=("pin pin4 sql" "sql pin pin4" "pin4 sql pin" "sql pin4 pin" "pin sql pin4" "pin4 pin sql")
for r in $(seq 1 $n); do for mib in "$@"; do
 C="--rows $rows --ops $ops --trials 3 --update-ops 1 --insert-batches 1 --cache-mib $mib"
 for e in ${P[$(((r-1)%6))]}; do f=$O/$rows-$mib-$e-$r; K="--key-format 2 --row-format 3 --wal 2"
  case $e in pin) bin/idx.exe $C $K;; pin4) bin/idx.exe $C $K --cache-ways 4;; sql) bin/sql.exe $C --checkpoint-frames 8168;; esac > $f.csv 2> $f.log || { echo "FAIL $f"; exit 1; }
 done; done; done; echo WAYS_DONE
