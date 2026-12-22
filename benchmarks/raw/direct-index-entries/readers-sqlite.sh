cd ~/rows || exit 1; export PINBENCH_WORK_DIR=$HOME/rows/scratch; mkdir -p s4 sql; s=$SECONDS
ord(){ case $(($1%6)) in 1) echo base same defer;; 2) echo defer same base;; 3) echo same defer base;; 4) echo base defer same;; 5) echo defer base same;; 0) echo same base defer;; esac; }
F="--rows 100000 --ops 100 --trials 1 --update-ops 1000 --insert-batches 120 --cache-mib 16"
for r in $(seq 1 12); do for c in $(ord $r | sed s/same/sql/); do
if [ $c = sql ]; then bin/sql --checkpoint-frames 8168 $F > sql/e2e-sql-$r.csv 2> sql/sql-$r.log; else bin/idx-$c --key-format 2 --row-format 3 --wal 2 $F > sql/e2e-$c-$r.csv 2> sql/$c-$r.log; fi || { echo FAIL $c $r; exit 1; }; done; done; echo sql $((SECONDS-s))s
export PINPROFILE_SECONDS=2 PINPROFILE_MIXES=mixed PINPROFILE_WORKERS=1,4 PINPROFILE_ROWS=100000
for r in $(seq 1 24); do for c in $(ord $r); do bin/prof-$c snapio > s4/snap-$c-$r.csv 2> s4/err || { echo FAIL; cat s4/err; exit 1; }; done; done
echo RE_DONE $((SECONDS-s))s
