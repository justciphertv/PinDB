# WAL space reuse at the default 64 MiB checkpoint threshold.
# usage: r64.sh <idx binary> <sqlite binary or -> <rounds rev1> <rounds rev2>; PINBENCH_WORK_DIR must be set
# off/same: identical settings, reuse off (their difference is noise); on: reuse on; sql: SQLite.
I=$1; Q=$2; N1=$3; N2=$4; rm -rf m; mkdir m; s=$SECONDS
F="--rows 100000 --ops 200 --trials 4 --insert-batches 300 --cache-mib 16"
P="--key-format 2 --row-format 3 --checkpoint-mib 64"
x(){ w=$1 c=$2 r=$3 u=$4; case $c in
 sql) $Q --checkpoint-frames 8168 $F --update-ops $u;;
 on) $I $F $P --update-ops $u --wal $w --wal-reuse 1;;
 *) $I $F $P --update-ops $u --wal $w --wal-reuse 0;; esac > m/w$w-$c-$r.csv 2> m/w$w-$c-$r.log || { echo "FAIL w$w $c $r"; tail -3 m/w$w-$c-$r.log; exit 1; }; }
for r in $(seq 1 $N1); do case $((r%4)) in 0) o="off same on sql";; 1) o="sql on same off";; 2) o="same sql off on";; 3) o="on off sql same";; esac
 for c in $o; do [ $c = sql ] && [ $Q = - ] && continue; x 1 $c $r 2500; done; echo "rev1 round $r $((SECONDS-s))s"; done
for r in $(seq 1 $N2); do case $((r%3)) in 0) o="off same on";; 1) o="on same off";; 2) o="same off on";; esac
 for c in $o; do x 2 $c $r 500; done; echo "rev2 round $r $((SECONDS-s))s"; done
echo RUNS_DONE
