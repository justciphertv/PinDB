#!/bin/bash
. ~/.cargo/env
S=~/p136c-status.txt; rm -f $S; O=~/p136c-out; rm -rf $O; mkdir -p $O
mkdir -p ~/pindb && cd ~/pindb && find . -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} + && tar xzf ~/pindb-src.tar.gz
echo "start $(date -u +%FT%TZ) rustc $(rustc --version)" >> $S
cargo fmt --all -- --check > $O/fmt.log 2>&1; echo "fmt rc=$?" >> $S
cargo clippy --workspace --all-targets --all-features -- -D warnings > $O/clippy.log 2>&1; echo "clippy rc=$?" >> $S
cargo test --workspace --all-targets > $O/test-default.log 2>&1; echo "default rc=$?" >> $S
cargo test --workspace --all-targets --all-features > $O/test-all.log 2>&1; echo "all rc=$?" >> $S
cargo test --workspace --all-targets --features pincore/windows-direct-journal > $O/test-direct.log 2>&1; echo "direct rc=$?" >> $S
cargo test --workspace --doc > $O/test-doc.log 2>&1; echo "doc rc=$?" >> $S
for f in default all direct doc; do echo "$f: $(grep -h '^test result' $O/test-$f.log | awk '{p+=$4; f+=$6} END {print p" passed, "f" failed"}')" >> $S; done
# Checkpoint lifecycle stress: the tests that raced on Linux, 20 rounds.
for i in $(seq 1 20); do cargo test -q -p pincore --lib -- checkpoint automatic_rotation failed_ crash_matrix wal_v2 disk_full 2>&1 | grep '^test result'; done | sed 's/finished in.*//' | sort | uniq -c > $O/stress-pincore.txt
for i in $(seq 1 3); do cargo test -q -p pinsql --test constraints --test index_query --test index_ddl 2>&1 | grep '^test result'; done | sed 's/finished in.*//' | sort | uniq -c > $O/stress-pinsql.txt
cat $O/stress-*.txt >> $S
cargo build --release -q -p pinfuzz > $O/fuzz-build.log 2>&1; echo "fuzz-build rc=$?" >> $S
rm -rf ~/fuzz-out && mkdir -p ~/fuzz-out/sql ~/fuzz-out/all ~/fuzz-out/v2
target/release/pinfuzz --target sql_exec --seconds 900 --seed 20261219 --out ~/fuzz-out/sql > $O/fuzz-sql.log 2>&1; echo "fuzz-sql rc=$?" >> $S
target/release/pinfuzz --target all --seconds 900 --seed 20261220 --out ~/fuzz-out/all > $O/fuzz-all.log 2>&1; echo "fuzz-all rc=$?" >> $S
target/release/pinfuzz --target wal_v2 --seconds 300 --seed 20261221 --out ~/fuzz-out/v2 > $O/fuzz-v2.log 2>&1; echo "fuzz-v2 rc=$?" >> $S
for i in $(seq 1 3); do cargo test -q -p pincore --test wal_v1_fixtures 2>&1 | grep "^test result"; done | sed "s/finished in.*//" | sort | uniq -c >> $S
cargo build --release -q -p pinpower > $O/pp-build.log 2>&1; rm -rf ~/pp && mkdir -p ~/pp && target/release/pinpower kill-cycles --db ~/pp/db --ledger ~/pp-ledger.txt --cycles 40 --writers 8 --min-ms 500 --max-ms 3000 --checkpoint-mib 1 --wal v2 > $O/kill-v2.log 2>&1; echo "kill-v2 rc=$? $(tail -1 $O/kill-v2.log)" >> $S
echo "end $(date -u +%FT%TZ)" >> $S
echo ALLDONE >> $S
