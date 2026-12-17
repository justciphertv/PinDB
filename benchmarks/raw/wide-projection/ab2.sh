#!/bin/bash
# Focused rerun after replacing the 64-slot stack buffer with a reused heap buffer.
E=D:/pindb-build/evidence/p135/proj
export PINBENCH_WORK_DIR='C:\Users\ciphe\AppData\Local\Temp\pindb-proj'
export PINPROFILE_ROWS=20000 PINPROFILE_TABLES=t_int,t_mixed,t_text PINPROFILE_SIZES=1,32,1024,10000
for r in 1 2 3 4 5 6 7 8; do
  if [ $((r%2)) -eq 1 ]; then o="ae357b2 4b3"; else o="4b3 ae357b2"; fi
  for b in $o; do
    mkdir -p /c/Users/ciphe/AppData/Local/Temp/pindb-proj; rm -rf /c/Users/ciphe/AppData/Local/Temp/pindb-proj/*
    $E/pinprofile-$b.exe projection > $E/g$r-$b.csv 2> $E/g$r-$b.err; echo "f$r $b rc=$? $(date +%T)"
  done
done
rm -rf /c/Users/ciphe/AppData/Local/Temp/pindb-proj
echo ABDONE
