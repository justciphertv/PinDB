#!/bin/bash
cd D:/pindb-build/wt-q137 || exit 1
export CARGO_TARGET_DIR=D:/pindb-build/target-q137sd TMP=D:/pindb-build/tmp TEMP=D:/pindb-build/tmp
O=D:/pindb-build/evidence/p135q/sqldiff; rm -rf $O; mkdir -p $O/work
echo "REV $(git rev-parse --short HEAD)" > $O/status.txt
cargo build --release -q -p pinsql --example sqldiff || { echo build-fail >> $O/status.txt; exit 1; }
python -I -c "import sqlite3,sys; print('python', sys.version.split()[0], 'sqlite', sqlite3.sqlite_version)" >> $O/status.txt
for p in base indexed; do for seed in 1 2 3 4 5; do
  rm -rf $O/work/*; flag=""; [ $p = indexed ] && flag="--unordered"
  $CARGO_TARGET_DIR/release/examples/sqldiff.exe --seed $seed --count 3000 --out $O --work $O/work --profile $p > /dev/null 2>> $O/err.txt
  python -I benchmarks/sqldiff.py --script $O/seed-$seed.sql --pinsql $O/seed-$seed.pinsql.txt $flag > $O/$p-$seed.txt 2>&1
  echo "$p seed $seed rc=$? $(head -1 $O/$p-$seed.txt)" >> $O/status.txt
done; done
echo SDDONE >> $O/status.txt
