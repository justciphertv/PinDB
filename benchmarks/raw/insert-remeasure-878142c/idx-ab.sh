#!/bin/bash
# Stage 1D: idxbench 100k rows, NVMe, 16 MiB cache; 3 rounds alternating order.
E=D:/pindb-build/evidence/p14q
W="$(cygpath -w "$LOCALAPPDATA/Temp/pindb-p14idx")"; mkdir -p "$(cygpath -u "$W")"
A="--rows 100000 --trials 3 --ops 10000 --update-ops 50 --insert-batches 3"
for r in 1 2 3; do
  if [ $r = 2 ]; then order="878142c 6b2e457 sqlite"; else order="6b2e457 878142c sqlite"; fi
  for b in $order; do
    if [ $b = sqlite ]; then exe=$E/sqlite-idxbench.exe; else exe=$E/idxbench-$b.exe; fi
    PINBENCH_WORK_DIR="$W" $exe $A > $E/ix$r-$b.csv 2>$E/ix$r-$b.err || echo "FAIL $b $r"
    echo "done $r $b $(date +%T)"
  done
done
rm -rf "$(cygpath -u "$W")"
echo IDXDONE
