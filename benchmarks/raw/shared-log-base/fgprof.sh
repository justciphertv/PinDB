# usage: fgprof.sh <first round> <last round> <exe suffix>; expects bin/, PINBENCH_WORK_DIR
mkdir -p p2; s=$SECONDS
ord(){ case $(($1%6)) in 1) echo base same defer;; 2) echo defer same base;; 3) echo same defer base;; 4) echo base defer same;; 5) echo defer base same;; 0) echo same base defer;; esac; }
export PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=200 PINPROFILE_COMMITS=100
for r in $(seq $1 $2); do for c in $(ord $r); do bin/prof-$c$3 writepath > p2/prof-$c-$r.csv 2> p2/err || { echo FAIL; cat p2/err; exit 1; }; done; done; echo RUNS_DONE $((SECONDS-s))s
