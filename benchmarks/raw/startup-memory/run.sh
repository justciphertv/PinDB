#!/bin/bash
E=D:/pindb-build/evidence/p135q/startup
X=D:/pindb-build/evidence/p135q/snap/pinprofile-head.exe
W=/c/Users/ciphe/AppData/Local/Temp/pindb-st
df -h /c > $E/disk-before.txt
mkdir -p $W
export PINBENCH_WORK_DIR=$(cygpath -w $W)
echo "A start $(date +%T)"
PINPROFILE_SIZES=10000,100000,1000000 PINPROFILE_TRIALS=20 PINPROFILE_DIRTY_COMMITS=50 PINPROFILE_MEMORY=1 PINPROFILE_SECONDS=1.5 \
  $X startup > $E/startup-1m.csv 2> $E/startup-1m.err; echo "A rc=$? $(date +%T)"
rm -rf "${W:?}"/*
df -h /c >> $E/disk-before.txt
PINPROFILE_SIZES=10000000 PINPROFILE_TRIALS=5 PINPROFILE_DIRTY_COMMITS=50 \
  $X startup > $E/startup-10m.csv 2> $E/startup-10m.err; echo "B rc=$? $(date +%T)"
rm -rf "${W:?}"
df -h /c > $E/disk-after.txt
echo STARTDONE
