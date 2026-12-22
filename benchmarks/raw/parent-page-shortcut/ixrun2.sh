# usage: ixrun2.sh <e2e rounds> <snapio rounds>. All six orders of base/same/defer in turn.
s=$SECONDS; mkdir -p m2
F="--rows 100000 --ops 100 --trials 1 --update-ops 1000 --insert-batches 120 --cache-mib 16 --key-format 2 --row-format 3 --wal 2"
ord(){ case $(($1%6)) in 1) echo base same defer;; 2) echo defer same base;; 3) echo same defer base;; 4) echo base defer same;; 5) echo defer base same;; 0) echo same base defer;; esac; }
for r in $(seq 1 $1); do for c in $(ord $r); do bin/idx-$c $F > m2/e2e-$c-$r.csv 2> m2/e2e-$c-$r.log || { echo FAIL; tail -3 m2/e2e-$c-$r.log; exit 1; }; done; done; echo e2e $((SECONDS-s))s
export PINPROFILE_SECONDS=2 PINPROFILE_MIXES=read,mixed PINPROFILE_WORKERS=1,4,16 PINPROFILE_ROWS=100000
for r in $(seq 1 $2); do for c in $(ord $r); do bin/prof-$c snapio > m2/snap-$c-$r.csv 2> m2/err || { cat m2/err; exit 1; }; done; done; echo snap $((SECONDS-s))s
echo RUNS_DONE
