#!/bin/bash
# Phase 13.6D competitive baseline: idxbench, 100k rows (or $ROWS), NVMe (C:) scratch,
# rounds with rotated order. Configs: base (c78a260), kf2old (key format 2, old balancing),
# kf1new / kf2new (new balancing), kf2new-w2 (plus WAL v2), sq (SQLite 3.55.0).
E=D:/pindb-build/evidence/p136d/idx
ROWS=${ROWS:-100000}
W='C:\Users\ciphe\AppData\Local\Temp\pindb-idx136d'
WU=/c/Users/ciphe/AppData/Local/Temp/pindb-idx136d
ARGS="--rows $ROWS --trials 3 --ops 5000 --update-ops 50 --insert-batches 3"
free_mb() { df -m /c | awk 'NR==2{print $4}'; }
run() {
  case $1 in
    base) $E/idxbench-base.exe $ARGS ;;
    kf2old) $E/idxbench-kf2old.exe $ARGS --key-format 2 ;;
    kf1old) $E/idxbench-kf2old.exe $ARGS --key-format 1 ;;
    kf1new2) $E/idxbench-new2.exe $ARGS --key-format 1 ;;
    kf2new2) $E/idxbench-new2.exe $ARGS --key-format 2 ;;
    kf1new3) $E/idxbench-new3.exe $ARGS --key-format 1 ;;
    kf2new3) $E/idxbench-new3.exe $ARGS --key-format 2 ;;
    kf1new) $E/idxbench-new.exe $ARGS --key-format 1 ;;
    kf2new) $E/idxbench-new.exe $ARGS --key-format 2 ;;
    kf2new-w2) $E/idxbench-new.exe $ARGS --key-format 2 --wal 2 ;;
    sq) $E/sqlite-idxbench.exe $ARGS ;;
  esac
}
configs=${CONFIGS:-"base kf2old kf1new kf2new kf2new-w2 sq"}
for r in ${ROUNDS:-1 2 3}; do
  set -- $configs
  case $r in 2) order=$(printf '%s\n' "$@" | tac | tr '\n' ' ') ;; 3) order="${*:2} $1" ;; *) order=$configs ;; esac
  for c in $order; do
    [ "$(free_mb)" -lt 2048 ] && { echo "ABORT low space $(free_mb)MB"; exit 1; }
    mkdir -p "$WU"
    echo "round $r $c start free=$(free_mb)MB $(date +%T)"
    PINBENCH_WORK_DIR="$W" run $c > $E/${TAG:-}r$r-$ROWS-$c.csv 2> $E/${TAG:-}r$r-$ROWS-$c.trials.csv || { echo "FAIL r$r $c"; tail -3 $E/${TAG:-}r$r-$ROWS-$c.trials.csv; }
    rm -rf "$WU"
  done
done
echo ABDONE
