# usage: onerowrun.sh <dir> <rounds> <exe suffix>; expects bin/, PINBENCH_WORK_DIR
export PINPROFILE_WAL=2 PINPROFILE_ROWS=100000 PINPROFILE_UPDATES=100 PINPROFILE_COMMITS=60
rm -rf $1; mkdir $1; s=$SECONDS
for r in $(seq 1 $2); do case $((r%3)) in 1) o="base cand same";; 2) o="same base cand";; 0) o="cand same base";; esac
for c in $o; do bin/raw-$c$3 writepath > $1/raw-$c-$r.csv 2> $1/err.log || { cat $1/err.log; exit 1; }; done; done; echo OK $((SECONDS-s))s
