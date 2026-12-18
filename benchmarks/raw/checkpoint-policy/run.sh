#!/bin/bash
# Phase 13.6A checkpoint policy benchmark, NVMe (C:), 3 rounds, policy order reversed on round 2.
E=D:/pindb-build/evidence/p136a
W='C:\Users\ciphe\AppData\Local\Temp\pindb-ck'
mkdir -p /c/Users/ciphe/AppData/Local/Temp/pindb-ck
df -h /c /d > $E/df-start.txt
for r in 1 2 3; do
  if [ $r = 2 ]; then P=256,128,64,32,16,manual; else P=manual,16,32,64,128,256; fi
  PINBENCH_WORK_DIR="$W" PINPROFILE_ROWS=100000 PINPROFILE_SECONDS=10 PINPROFILE_POLICIES=$P \
    $E/pinprofile-ckpt.exe checkpoint > $E/r$r.csv 2> $E/r$r.err
  echo "round $r rc=$?" >> $E/run.log
  df -h /c >> $E/run.log
done
df -h /c /d > $E/df-end.txt
echo RUNDONE >> $E/run.log
