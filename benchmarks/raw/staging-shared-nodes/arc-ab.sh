#!/bin/bash
E=D:/pindb-build/evidence/p14q; W='C:\Users\ciphe\AppData\Local\Temp\pindb-b14'; D=C:/Users/ciphe/AppData/Local/Temp/pindb-b14
export PINBENCH_WORK_DIR="$W" PINPROFILE_ROWS=100000 PINPROFILE_COMMITS=20
for r in 1 2 3 4 5; do
  if [ $((r % 2)) -eq 1 ]; then order="copycount-base arc"; else order="arc copycount-base"; fi
  for b in $order; do
    rm -rf $D/*; PINPROFILE_BATCHES=128,512 PINPROFILE_LAYOUTS=scattered,clustered,mixed $E/pinprofile-$b.exe batch > $E/arc-r$r-$b.csv 2>$E/arc-r$r-$b.err; echo "round $r $b rc=$?"
    rm -rf $D/*; PINPROFILE_BATCHES=2000 PINPROFILE_LAYOUTS=sequential $E/pinprofile-$b.exe batch > $E/arcseq-r$r-$b.csv 2>$E/arcseq-r$r-$b.err; echo "round $r seq $b rc=$?"
  done
done
echo ABDONE
