#!/bin/bash
# Stage 5B: 8 alternating rounds, 95768ac (locked snapshot loads) vs head (e0c2437 + 5B harness).
E=D:/pindb-build/evidence/p135q/snap
W=/c/Users/ciphe/AppData/Local/Temp/pindb-snap5b; mkdir -p $W
export PINBENCH_WORK_DIR=$(cygpath -w $W) PINPROFILE_ROWS=200000 PINPROFILE_WORKERS=1,4,8,16,32,64 PINPROFILE_MIXES=read,mixed,writeheavy,write PINPROFILE_SECONDS=2 PINPROFILE_CHECKPOINT=1
df -h /c > $E/disk.txt
for r in 1 2 3 4 5 6 7 8; do
  if [ $((r % 2)) -eq 1 ]; then order="95768ac head"; else order="head 95768ac"; fi
  for b in $order; do
    rm -rf "${W:?}"/*
    $E/pinprofile-$b.exe snapio > $E/r$r-$b.csv 2> $E/r$r-$b.err; echo "round $r $b rc=$? $(date +%T)"
  done
done
rm -rf "${W:?}"
df -h /c >> $E/disk.txt
echo ABDONE
