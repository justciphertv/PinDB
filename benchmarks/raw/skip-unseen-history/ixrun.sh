# usage: ixrun.sh <e2e rounds> <profile rounds> <snapio rounds>; expects bin/{idx,prof}-{base,same,defer}, bin/sql, PINBENCH_WORK_DIR
s=$SECONDS; [ -f bin/sql ] && Q=sql
F="--rows 100000 --ops 200 --trials 3 --update-ops 300 --insert-batches 40 --cache-mib 16"
x(){ if [ $1 = sql ]; then bin/sql --checkpoint-frames 8168 $F; else bin/idx-$1 --key-format 2 --row-format 3 --wal 2 $F; fi > m/e2e-$1-$2.csv 2> m/e2e-$1-$2.log || { echo FAIL $1; tail -3 m/e2e-$1-$2.log; exit 1; }; }
mkdir -p m
for r in $(seq 1 $1); do case $((r%4)) in 1) o="base defer same $Q";; 2) o="$Q same defer base";; 3) o="same $Q base defer";; 0) o="defer base $Q same";; esac; for c in $o; do x $c $r; done; done; echo e2e $((SECONDS-s))s
export PINPROFILE_WAL=2 PINPROFILE_ROWS=100000 PINPROFILE_UPDATES=300 PINPROFILE_COMMITS=40
for r in $(seq 1 $2); do case $((r%3)) in 1) o="base defer same";; 2) o="same base defer";; 0) o="defer same base";; esac; for c in $o; do bin/prof-$c writepath > m/prof-$c-$r.csv 2> m/err || { cat m/err; exit 1; }; done; done; echo prof $((SECONDS-s))s
for r in $(seq 1 $3); do case $((r%3)) in 1) o="base defer same";; 2) o="same base defer";; 0) o="defer same base";; esac; for c in $o; do PINPROFILE_SECONDS=2 bin/prof-$c snapio > m/snap-$c-$r.csv 2> m/err || { cat m/err; exit 1; }; done; done; echo snap $((SECONDS-s))s
echo RUNS_DONE
