# off/same: reuse off (identical settings); on: reuse on; sql: SQLite. 8 MiB checkpoints everywhere.
cd ~/reuse; ls ~/onerow/bin ~/leaf/bin | tr '\n' ' '; cp ~/onerow/bin/sql bin/sql; rm -rf m; mkdir m; export PINBENCH_WORK_DIR=$HOME/reuse/scratch; s=$SECONDS
F="--rows 100000 --ops 200 --trials 1 --update-ops 300 --insert-batches 120 --cache-mib 16"
P="--key-format 2 --row-format 3 --checkpoint-mib 8"
x(){ case $1 in sql) bin/sql --checkpoint-frames 1021 $F;; off|same) bin/idx-cand $F $P --wal $3 --wal-reuse 0;; on) bin/idx-cand $F $P --wal $3 --wal-reuse 1;; esac > m/w$3-$1-$2.csv 2> m/w$3-$1-$2.log || { echo FAIL $1; tail -3 m/w$3-$1-$2.log; exit 1; }; }
for r in $(seq 1 12); do case $((r%4)) in 0) o="off same on sql";; 1) o="sql on same off";; 2) o="same sql off on";; 3) o="on off sql same";; esac; for c in $o; do x $c $r 2; done; done; echo v2 $((SECONDS-s))s
for r in $(seq 1 8); do case $((r%3)) in 0) o="off same on";; 1) o="on same off";; 2) o="same off on";; esac; for c in $o; do x $c $r 1; done; done; echo v1 $((SECONDS-s))s
# default path: old build against new build, reuse off, default 64 MiB checkpoints
D="--key-format 2 --row-format 3 --wal 2"
for r in $(seq 1 10); do case $((r%3)) in 0) o="base cand base2";; 1) o="cand base2 base";; 2) o="base2 base cand";; esac; for c in $o; do bin/idx-${c%2} $F $D > m/d-$c-$r.csv 2>/dev/null || exit 1; done; done; echo def $((SECONDS-s))s
tar czf m.tgz m
