#!/bin/bash
# Follow-up: build cur2 (B+tree/parser changes), item-3 paired trials, perf of descent and parse.
. ~/.cargo/env
S=~/s2-status.txt; rm -f $S; mkdir -p ~/s2-out ~/bench
mkdir -p ~/s-cur2 && cd ~/s-cur2 && find . -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} + && tar xzf ~/s-cur2.tar.gz
cargo build --release -q -p pinprofile 2>>~/s2-err.log; echo "build cur2 rc=$?" >> $S
cp target/release/pinprofile ~/s-out/pinprofile-cur2
cd ~/s-out
export PINBENCH_WORK_DIR=$HOME/bench
for r in $(seq 1 15); do
  if [ $((r % 2)) = 1 ]; then order="1977d6c ae8674c cur"; else order="cur ae8674c 1977d6c"; fi
  for b in $order; do
    PINPROFILE_TABLES=texts PINPROFILE_SIZES=1 ./pinprofile-$b results > ~/s2-out/res-$r-$b.csv 2>>~/s2-err.log
    PINPROFILE_TABLES=texts PINPROFILE_SIZES=1 PINPROFILE_WORKERS=1 PINPROFILE_SECONDS=1.5 ./pinprofile-$b workers > ~/s2-out/wrk-$r-$b.csv 2>>~/s2-err.log
  done
  echo "text round $r" >> $S
done
PERF=/usr/lib/linux-tools-6.8.0-155/perf
if sudo -n true 2>/dev/null; then SUDO="sudo -E"; else SUDO=""; fi
for st in raw_get typed_point typed_scan_setup sql_visit_borrowed; do
  PINPROFILE_STAGE=$st PINPROFILE_TRIALS=40 $SUDO $PERF record -F 4000 --delay=15000 -o ~/s2-out/perf-$st.data ./pinprofile-cur2 rows > ~/s2-out/rows-$st.csv 2>>~/s2-err.log
  $SUDO $PERF report -i ~/s2-out/perf-$st.data --no-children --comm pinprofile-cur2 --percent-limit 1.5 --stdio 2>/dev/null | grep -v "^#" | grep -v "^$" | head -40 > ~/s2-out/perf-$st.txt
  echo "perf $st" >> $S
done
PINPROFILE_STAGE=parse PINPROFILE_TRIALS=40 $SUDO $PERF record -F 4000 --delay=8000 -o ~/s2-out/perf-parse.data ./pinprofile-cur2 frontend > /dev/null 2>>~/s2-err.log; $SUDO $PERF report -i ~/s2-out/perf-parse.data --no-children --comm pinprofile-cur2 --percent-limit 1.5 --stdio 2>/dev/null | grep -v "^#" | grep -v "^$" | head -40 > ~/s2-out/perf-parse.txt
PINPROFILE_TRIALS=10 ./pinprofile-cur2 frontend > ~/s2-out/frontend-cur2.csv 2>>~/s2-err.log
PINPROFILE_TRIALS=10 ./pinprofile-cur frontend > ~/s2-out/frontend-cur.csv 2>>~/s2-err.log
echo ALLDONE >> $S
