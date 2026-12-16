#!/bin/bash
# RSS retention: results mode on the main thread, cur3 cache on/off and 1977d6c, 3 rounds.
. ~/.cargo/env
S=~/s3-status.txt; rm -f $S; mkdir -p ~/s3-out ~/bench
until grep -q ALLDONE ~/s2-status.txt 2>/dev/null; do sleep 20; done
for v in cur3 1977d6c-b; do
  mkdir -p ~/s-$v && cd ~/s-$v && find . -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} + && tar xzf ~/s-$v.tar.gz
  cargo build --release -q -p pinprofile 2>>~/s3-err.log; echo "build $v rc=$?" >> $S
  cp target/release/pinprofile ~/s-out/pinprofile-$v
done
cd ~/s-out; export PINBENCH_WORK_DIR=$HOME/bench PINPROFILE_TABLES=narrow,wide,blobs PINPROFILE_SIZES=1024,10000,100000
for r in 1 2 3; do
  ./pinprofile-1977d6c-b results > ~/s3-out/r$r-orig.csv 2>>~/s3-err.log
  ./pinprofile-cur3 results > ~/s3-out/r$r-cache.csv 2>>~/s3-err.log
  PINPROFILE_CACHE=off ./pinprofile-cur3 results > ~/s3-out/r$r-off.csv 2>>~/s3-err.log
  echo "rss round $r" >> $S
done
echo ALLDONE >> $S
