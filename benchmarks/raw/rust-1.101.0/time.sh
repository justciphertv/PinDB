#!/bin/bash
# Rust 1.98.1 against 1.101.0 on one source tree. usage: time.sh <rounds>
# old: 1.98.1; sam: a copy of the same 1.98.1 binaries (noise control); new: 1.101.0.
. ~/.cargo/env; cd ~/r1101 || exit 1; export PINBENCH_WORK_DIR=~/r1101/scratch; mkdir -p scratch bin t
b(){ RUSTUP_TOOLCHAIN=$1 CARGO_TARGET_DIR=~/r1101/rel-$2 cargo build --release --locked --offline -p pinsql --manifest-path src/Cargo.toml --example idxbench --example joinbench > bin/$2.log 2>&1 || { echo "BUILD_FAIL $2"; tail bin/$2.log; exit 1; }
 for e in idxbench joinbench; do cp rel-$2/release/examples/$e bin/$2-$e || exit 1; done; }
if [ ! -x bin/sam-joinbench ]; then b 1.98.1 old; b 1.101.0 new; for e in idxbench joinbench; do cp bin/old-$e bin/sam-$e; done; ls -l bin; fi
s=$SECONDS
x(){ bin/$1-idxbench --rows 100000 --ops 2000 --trials 1 --update-ops 300 --insert-batches 40 --cache-mib 16 --wal 2 --key-format 2 --row-format 3 > t/$1-idx-$2.csv 2> t/$1-idx-$2.log || { echo "FAIL idx $1 $2"; tail -3 t/$1-idx-$2.log; exit 1; }
 bin/$1-joinbench --trials 1 > t/$1-join-$2.csv 2> t/$1-join-$2.log || { echo "FAIL join $1 $2"; tail -3 t/$1-join-$2.log; exit 1; }; }
for r in $(seq 1 $1); do case $((r%6)) in 0) o="old sam new";; 1) o="new sam old";; 2) o="sam old new";; 3) o="new old sam";; 4) o="sam new old";; 5) o="old new sam";; esac
 for c in $o; do x $c $r; done; echo "round $r $((SECONDS-s))s"; done
echo TIME_DONE
