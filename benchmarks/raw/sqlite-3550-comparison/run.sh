#!/bin/bash
# Stage 6: PinDB (HEAD, default two-flush; and windows-direct-journal) vs SQLite 3.55.0.
# NVMe (C:), 100k rows, 16 MiB cache both sides, 3 rounds, order rotated each round.
E=D:/pindb-build/evidence/p135q/sqlite
W=/c/Users/ciphe/AppData/Local/Temp/pindb-sq; mkdir -p $W
export PINBENCH_WORK_DIR=$(cygpath -w $W)
SA="--rows 100000 --trials 3 --ops 10000 --update-ops 200 --cache-mib 16"
IA="--rows 100000 --trials 3 --ops 10000 --update-ops 50 --insert-batches 3 --cache-mib 16"
df -h /c > $E/disk.txt
for r in 1 2 3; do
  case $r in 1) order="pindb direct sqlite";; 2) order="sqlite pindb direct";; 3) order="direct sqlite pindb";; esac
  for b in $order; do
    for t in sqlbench idxbench; do
      [ $t = sqlbench ] && A=$SA || A=$IA
      case $b in pindb) x=$E/$t-head.exe;; direct) x=$E/$t-direct.exe;; sqlite) x=$E/sqlite-$t-3550.exe;; esac
      rm -rf "${W:?}"/*
      $x $A > $E/$t-r$r-$b.csv 2> $E/$t-r$r-$b.err || echo "FAIL $t $b $r"
      echo "done $r $b $t $(date +%T)"
    done
  done
done
rm -rf "${W:?}"
df -h /c >> $E/disk.txt
echo SQDONE
