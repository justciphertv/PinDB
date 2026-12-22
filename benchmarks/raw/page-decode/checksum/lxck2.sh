# Repeats the failing bulk load on Linux with Windows' eight-page joined writes and the bad-page saver.
. ~/.cargo/env; mkdir -p ~/ckl && cd ~/ckl || exit 1
while ! grep -q 'RE_END' ~/ext/lxre.out; do sleep 3; done
rm -rf src; mkdir -p src out pages && tar xzf ~/qual-7108541/src.tar.gz -C src || exit 1
sed -i 's/if cfg!(windows) { 8 } else { 1 }/8/' src/crates/pincore/src/file_pages.rs; grep -n 'const MAX_RUN_PAGES' src/crates/pincore/src/file_pages.rs
tr -d '\r' < src/crates/pincore/src/format.rs > f.tmp && mv f.tmp src/crates/pincore/src/format.rs; tr -d '\r' < diag.patch > d.patch; (cd src && patch -p1 < ../d.patch) || { echo PATCH_FAIL; exit 1; }
CARGO_TARGET_DIR=~/ckl/target cargo build -q --release --locked --manifest-path src/Cargo.toml -p pinsql --example idxbench || { echo BUILD_FAIL; exit 1; }
cp target/release/examples/idxbench idx; df -h ~ | tail -1
lane(){ mkdir -p w$1; for i in $(seq 1 $2); do PINBENCH_WORK_DIR=$HOME/ckl/w$1 PINDIAG_DIR=$HOME/ckl/pages RUST_BACKTRACE=1 ./idx --rows 1000000 --ops 500 --trials 1 --update-ops 1 --insert-batches 1 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > out/$1-$i.csv 2> out/$1-$i.log; rc=$?
 if [ $rc != 0 ] || grep -q BADPAGE out/$1-$i.log; then echo "lane $1 FAIL run $i rc $rc"; return; fi; done; echo "lane $1 CLEAN $2"; }
s=$(date +%s); for l in 1 2 3; do lane $l 16 & done; wait; echo "CK_END $(( $(date +%s)-s ))s"
