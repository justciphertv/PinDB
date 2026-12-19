#!/bin/bash
. ~/.cargo/env
S=~/p136d-status.txt; rm -f $S; O=~/p136d-out; rm -rf $O; mkdir -p $O
mkdir -p ~/pindb && cd ~/pindb && find . -mindepth 1 -maxdepth 1 ! -name target -exec rm -rf {} + && tar xzf ~/pindb-src.tar.gz
echo "start $(date -u +%FT%TZ) rustc $(rustc --version)" >> $S
cargo fmt --all -- --check > $O/fmt.log 2>&1; echo "fmt rc=$?" >> $S
cargo clippy --workspace --all-targets --all-features -- -D warnings > $O/clippy.log 2>&1; echo "clippy rc=$?" >> $S
# Key format 1: default, and every feature except test-key-format-2. Key format 2: alone, and all features.
cargo test --workspace --all-targets > $O/test-kf1.log 2>&1; echo "kf1 rc=$?" >> $S
cargo test --workspace --all-targets --features pincore/fuzzing,pincore/force-portable-crc32c,pincore/windows-direct-journal,pincore/staging-profile,pinpower/windows-direct-journal > $O/test-kf1all.log 2>&1; echo "kf1all rc=$?" >> $S
cargo test --workspace --all-targets --features pincore/test-key-format-2 > $O/test-kf2.log 2>&1; echo "kf2 rc=$?" >> $S
cargo test --workspace --all-targets --all-features > $O/test-all.log 2>&1; echo "all rc=$?" >> $S
cargo test --workspace --doc > $O/test-doc.log 2>&1; echo "doc rc=$?" >> $S
for f in kf1 kf1all kf2 all doc; do echo "$f: $(grep -h '^test result' $O/test-$f.log | awk '{p+=$4; f+=$6; n++} END {print p" passed, "f" failed, "n" binaries"}')" >> $S; done
# New balancing, key format 2 and migration tests, repeated; recovery matrix on both formats.
for i in $(seq 1 10); do cargo test -q -p pincore --lib -- btree:: write_back:: migrate both_key_formats crash_matrix 2>&1 | grep '^test result'; done | sed 's/finished in.*//' | sort | uniq -c > $O/stress-kf1.txt
for i in $(seq 1 10); do cargo test -q -p pincore --lib --features test-key-format-2 -- btree:: write_back:: migrate relational:: crash_matrix 2>&1 | grep '^test result'; done | sed 's/finished in.*//' | sort | uniq -c > $O/stress-kf2.txt
for i in $(seq 1 3); do cargo test -q -p pinsql --features pincore/test-key-format-2 --test constraints --test index_query --test index_ddl 2>&1 | grep '^test result'; done | sed 's/finished in.*//' | sort | uniq -c > $O/stress-pinsql-kf2.txt
cat $O/stress-*.txt >> $S
cargo build --release -q -p pinfuzz -p pinpower > $O/fuzz-build.log 2>&1; echo "build rc=$?" >> $S
rm -rf ~/fuzz-out && mkdir -p ~/fuzz-out/sql ~/fuzz-out/ck ~/fuzz-out/all
target/release/pinfuzz --target sql_exec --seconds 900 --seed 20261219 --out ~/fuzz-out/sql > $O/fuzz-sql.log 2>&1; echo "fuzz-sql rc=$?" >> $S
target/release/pinfuzz --target compact_key --seconds 900 --seed 20261220 --out ~/fuzz-out/ck > $O/fuzz-ck.log 2>&1; echo "fuzz-ck rc=$?" >> $S
target/release/pinfuzz --target all --seconds 900 --seed 20261221 --out ~/fuzz-out/all > $O/fuzz-all.log 2>&1; echo "fuzz-all rc=$?" >> $S
rm -rf ~/pp ~/pp-ledger.txt && mkdir -p ~/pp && target/release/pinpower kill-cycles --db ~/pp/db --ledger ~/pp-ledger.txt --cycles 20 --writers 8 --min-ms 500 --max-ms 3000 --checkpoint-mib 1 > $O/kill.log 2>&1; echo "kill rc=$? $(tail -1 $O/kill.log)" >> $S
echo "end $(date -u +%FT%TZ)" >> $S
echo ALLDONE >> $S
