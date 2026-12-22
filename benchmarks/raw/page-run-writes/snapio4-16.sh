cd ~/pr || exit 1; export PINBENCH_WORK_DIR=$HOME/pr/scratch PINPROFILE_SECONDS=2 PINPROFILE_MIXES=mixed PINPROFILE_WORKERS=4,16 PINPROFILE_ROWS=100000; rm -rf s2; mkdir s2; s=$SECONDS
ord(){ case $(($1%6)) in 1) echo base same defer;; 2) echo defer same base;; 3) echo same defer base;; 4) echo base defer same;; 5) echo defer base same;; 0) echo same base defer;; esac; }
for r in $(seq 1 12); do for c in $(ord $r); do bin/prof-$c snapio > s2/snap-$c-$r.csv 2> s2/err || { echo FAIL; exit 1; }; done; done; tar czf ~/s2.tgz s2; echo SNAP_DONE $((SECONDS-s))s
