# WAL space reuse on the current engine: record revision 2, 64 MiB checkpoints, against SQLite.
# usage: r2.sh <rounds>; run from a directory holding bin/idx and bin/sql, with PINBENCH_WORK_DIR set
# off/same: identical settings, reuse off (their difference is noise); on: reuse on; sql: SQLite.
rm -rf m; mkdir m; s=$SECONDS
F="--rows 100000 --ops 100 --trials 4 --insert-batches 300 --cache-mib 16 --update-ops 500"
P="--key-format 2 --row-format 3 --checkpoint-mib 64 --wal 2"
x(){ case $1 in sql) bin/sql --checkpoint-frames 8168 $F;; on) bin/idx $F $P --wal-reuse 1;; *) bin/idx $F $P --wal-reuse 0;; esac > m/w2-$1-$2.csv 2> m/w2-$1-$2.log || { echo "FAIL $1 $2"; tail -3 m/w2-$1-$2.log; exit 1; }; }
for r in $(seq 1 $1); do case $((r%4)) in 0) o="off same on sql";; 1) o="sql on same off";; 2) o="same sql off on";; 3) o="on off sql same";; esac
 for c in $o; do x $c $r; done; echo "round $r $((SECONDS-s))s"; done
echo RUNS_DONE
