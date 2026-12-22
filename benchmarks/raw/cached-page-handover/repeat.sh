cd ~/own; export PINBENCH_WORK_DIR=$HOME/own/scratch; rm -rf s4; mkdir -p s4; s=$SECONDS
ord(){ case $(($1%6)) in 1) echo base same defer;; 2) echo defer same base;; 3) echo same defer base;; 4) echo base defer same;; 5) echo defer base same;; 0) echo same base defer;; esac; }
( export PINPROFILE_SECONDS=2 PINPROFILE_MIXES=mixed PINPROFILE_WORKERS=1,4 PINPROFILE_ROWS=100000
for r in $(seq 1 24); do for c in $(ord $r); do bin/prof-$c snapio > s4/snap-$c-$r.csv 2> s4/err || { echo FAIL; cat s4/err; exit 1; }; done; done ) || exit 1; echo snap $((SECONDS-s))s
bash ~/fgprof.sh 7 18 || exit 1
echo RE_DONE $((SECONDS-s))s
