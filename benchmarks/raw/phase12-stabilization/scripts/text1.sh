#!/bin/bash
# Item 3: single-row TEXT point query, alternating order, counted (results) and uncounted (workers=1).
cd /d/pindb-build/evidence/p12s; O=text1; export PINBENCH_WORK_DIR="$(cygpath -w "$LOCALAPPDATA/Temp/pindb-p12s")"
export PINPROFILE_TABLES=texts PINPROFILE_SIZES=1
for r in $(seq 1 15); do
  if [ $((r % 2)) = 1 ]; then order="1977d6c ae8674c cache"; else order="cache ae8674c 1977d6c"; fi
  for b in $order; do
    ./pinprofile-$b.exe results > $O/res-$r-$b.csv 2>>$O/err.log
    PINPROFILE_WORKERS=1 PINPROFILE_SECONDS=1.5 ./pinprofile-$b.exe workers > $O/wrk-$r-$b.csv 2>>$O/err.log
  done
  echo "round $r"
done
echo TEXTDONE
