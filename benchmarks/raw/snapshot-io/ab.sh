#!/bin/bash
E=D:/pindb-build/evidence/p14q/snapio
W='C:\Users\ciphe\AppData\Local\Temp\pindb-snapab'
mkdir -p /c/Users/ciphe/AppData/Local/Temp/pindb-snapab
export PINPROFILE_ROWS=200000 PINPROFILE_WORKERS=1,4,16,64 PINPROFILE_MIXES=read,mixed,write PINPROFILE_SECONDS=2 PINBENCH_WORK_DIR="$W"
for r in 1 2 3; do
  if [ $((r % 2)) -eq 1 ]; then order="95768ac head"; else order="head 95768ac"; fi
  for b in $order; do
    rm -rf /c/Users/ciphe/AppData/Local/Temp/pindb-snapab/*
    echo "round $r $b start $(date +%T)"
    $E/pinprofile-$b.exe snapio > $E/r$r-$b.csv 2> $E/r$r-$b.err; echo "round $r $b rc=$? $(date +%T)"
  done
done
rm -rf /c/Users/ciphe/AppData/Local/Temp/pindb-snapab
echo ABDONE
