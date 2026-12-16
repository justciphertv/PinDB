#!/bin/bash
# Windows NVMe: results x3 rounds and workers x1 round, four configurations, alternating.
cd /d/pindb-build/evidence/p12s; mkdir -p win
export PINBENCH_WORK_DIR="$(cygpath -w "$LOCALAPPDATA/Temp/pindb-p12s")"
run() { local name=$1 bin=$2 mode=$3; shift 3; env "$@" ./pinprofile-$bin.exe $mode > win/$name.csv 2>>win/err.log; echo "$name rc=$?"; }
for r in 1 2 3; do
  run r$r-orig 1977d6c results; run r$r-contig ae8674c results; run r$r-cache cache results; run r$r-off cache results PINPROFILE_CACHE=off
done
run w1-orig 1977d6c workers PINPROFILE_SECONDS=1; run w1-contig ae8674c workers PINPROFILE_SECONDS=1
run w1-cache cache workers PINPROFILE_SECONDS=1; run w1-off cache workers PINPROFILE_SECONDS=1 PINPROFILE_CACHE=off
echo WINDONE
