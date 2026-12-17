#!/bin/bash
. ~/.cargo/env
S=~/p135-status.txt; rm -f $S; O=~/p135-out; rm -rf $O; mkdir -p $O
mkdir -p ~/pindb && cd ~/pindb && find . -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} + && tar xzf ~/pindb-src.tar.gz
echo "start $(date -u +%FT%TZ) rustc $(rustc --version)" >> $S
cargo fmt --all -- --check > $O/fmt.log 2>&1; echo "fmt rc=$? $(date -u +%T)" >> $S
cargo clippy --workspace --all-targets --all-features -- -D warnings > $O/clippy.log 2>&1; echo "clippy rc=$? $(date -u +%T)" >> $S
cargo test --workspace --all-targets > $O/test-default.log 2>&1; echo "default rc=$? $(date -u +%T)" >> $S
cargo test --workspace --all-targets --all-features > $O/test-all.log 2>&1; echo "all rc=$? $(date -u +%T)" >> $S
cargo test --workspace --all-targets --features pincore/windows-direct-journal > $O/test-direct.log 2>&1; echo "direct rc=$? $(date -u +%T)" >> $S
cargo test --workspace --doc > $O/test-doc.log 2>&1; echo "doc rc=$? $(date -u +%T)" >> $S
for f in default all direct doc; do echo "$f: $(grep -h '^test result' $O/test-$f.log | awk '{p+=$4; f+=$6} END {print p" passed, "f" failed"}')" >> $S; done
# Constraint, index and recovery stress: repeat the concurrency, parity and crash tests.
for i in $(seq 1 10); do cargo test -q -p pincore --lib -- constraint_integration index_integration crash_matrix 2>&1 | grep '^test result'; done | sed 's/finished in.*//' | sort | uniq -c > $O/stress-pincore.txt
for i in $(seq 1 3); do cargo test -q -p pinsql --test constraints --test index_query --test index_ddl 2>&1 | grep '^test result'; done | sed 's/finished in.*//' | sort | uniq -c > $O/stress-pinsql.txt
cat $O/stress-*.txt >> $S
# SQL differential against the system sqlite3 module.
cargo build --release -q -p pinsql --example sqldiff > $O/sqldiff-build.log 2>&1; echo "sqldiff-build rc=$?" >> $S
rm -rf ~/sqldiff && mkdir -p ~/sqldiff/work
for p in base indexed; do for seed in 1 2 3 4 5; do
  rm -rf ~/sqldiff/work/*; flag=""; [ $p = indexed ] && flag="--unordered"
  target/release/examples/sqldiff --seed $seed --count 3000 --out ~/sqldiff --work ~/sqldiff/work --profile $p > /dev/null 2>> $O/sqldiff.err
  python3 -I benchmarks/sqldiff.py --script ~/sqldiff/seed-$seed.sql --pinsql ~/sqldiff/seed-$seed.pinsql.txt $flag > $O/sqldiff-$p-$seed.txt 2>&1
  echo "sqldiff $p seed $seed rc=$?" >> $S
done; done
python3 -c "import sqlite3; print('sqlite', sqlite3.sqlite_version)" >> $S
cargo build --release -q -p pinfuzz > $O/fuzz-build.log 2>&1; echo "fuzz-build rc=$? $(date -u +%T)" >> $S
rm -rf ~/fuzz-out && mkdir -p ~/fuzz-out/sql ~/fuzz-out/all
target/release/pinfuzz --target sql_exec --seconds 900 --seed 20261217 --out ~/fuzz-out/sql > $O/fuzz-sql.log 2>&1; echo "fuzz-sql rc=$? $(date -u +%T)" >> $S
target/release/pinfuzz --target all --seconds 900 --seed 20261218 --out ~/fuzz-out/all > $O/fuzz-all.log 2>&1; echo "fuzz-all rc=$? $(date -u +%T)" >> $S
echo "end $(date -u +%FT%TZ)" >> $S
echo ALLDONE >> $S
