#!/bin/bash
# Phase 12 stabilization: build cur + baselines, run results (single worker) and workers matrices.
. ~/.cargo/env
S=~/s-status.txt; rm -f $S; mkdir -p ~/s-out ~/bench
for v in cur 1977d6c ae8674c; do
  mkdir -p ~/s-$v && cd ~/s-$v && find . -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} + && tar xzf ~/s-$v.tar.gz
  cargo build --release -q -p pinprofile 2>>~/s-err.log; echo "build $v rc=$?" >> $S
  cp target/release/pinprofile ~/s-out/pinprofile-$v
done
cd ~/s-out
run() { # name binary env...
  local name=$1 bin=$2; shift 2
  env "$@" PINBENCH_WORK_DIR=$HOME/bench ./pinprofile-$bin $MODE > $name.csv 2>>~/s-err.log
}
MODE=results
for r in 1 2 3; do
  run r$r-orig 1977d6c; run r$r-contig ae8674c; run r$r-cache cur; run r$r-off cur PINPROFILE_CACHE=off
  echo "results round $r" >> $S
done
MODE=workers
for r in 1 2; do
  run w$r-orig 1977d6c PINPROFILE_SECONDS=1; run w$r-contig ae8674c PINPROFILE_SECONDS=1
  run w$r-cache cur PINPROFILE_SECONDS=1; run w$r-off cur PINPROFILE_SECONDS=1 PINPROFILE_CACHE=off
  echo "workers round $r" >> $S
done
for c in orig:1977d6c contig:ae8674c cache:cur off:cur; do
  n=${c%%:*}; b=${c##*:}; extra=; [ $n = off ] && extra=PINPROFILE_CACHE=off
  run m-$n $b PINPROFILE_ROWS=1000000 PINPROFILE_TABLES=narrow,nullable PINPROFILE_SIZES=10000,100000,1000000 PINPROFILE_WORKERS=1,4,8 PINPROFILE_SECONDS=2 $extra
done
echo "million done" >> $S
echo ALLDONE >> $S
