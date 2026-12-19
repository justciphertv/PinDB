#!/bin/bash
# Matrix runner: 3 alternating rounds x {key format 1,2} x {WAL v1,v2}, profiled and plain builds.
# Usage: run.sh <scratch-dir> <out-dir>   (one benchmark process at a time)
SCR=$1; OUT=$2
PROF=D:/pindb-build/target-wp/release/pinprofile.exe
PLAIN=D:/pindb-build/target-wp-plain/release/pinprofile.exe
mkdir -p "$SCR" "$OUT"
export PINBENCH_WORK_DIR=$SCR PINPROFILE_ROWS=100000 PINPROFILE_COMMITS=12 PINPROFILE_UPDATES=300
CFGS=("1 1" "2 1" "1 2" "2 2")
ORDERS=("0 1 2 3" "3 2 1 0" "2 3 0 1")
for r in 1 2 3; do
  for i in ${ORDERS[$((r-1))]}; do
    set -- ${CFGS[$i]}; kf=$1; wal=$2
    for build in prof plain; do
      exe=$PROF; [ $build = plain ] && exe=$PLAIN
      f="$OUT/pw-$build-kf$kf-wal$wal-r$r.csv"
      echo "$(date +%T) $f"
      PINPROFILE_KEYFMT=$kf PINPROFILE_WAL=$wal "$exe" writepath > "$f" 2> "$f.err" || echo FAIL $f
    done
  done
  f="$OUT/hist-kf2-wal1-r$r.csv"
  echo "$(date +%T) $f"
  PINPROFILE_KEYFMT=2 PINPROFILE_WAL=1 "$PROF" writepath history > "$f" 2> "$f.err" || echo FAIL $f
done
echo DONE
