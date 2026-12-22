. ~/.cargo/env; cd ~/leaf || exit 1; rm -rf boxed; mkdir boxed; tar xzf ~/qual-5a88728/src.tar.gz -C boxed; find boxed -name '*.rs' -exec sed -i 's/\r$//' {} +
(cd boxed && patch -p1 --binary -s < ~/leaf3.patch) || { echo PATCH_FAIL; exit 1; }
(cd boxed && find crates -name '*.rs' -exec touch {} + && CARGO_TARGET_DIR=~/leaf/t-leaf cargo build -q --release --locked -p pinprofile && cp ~/leaf/t-leaf/release/pinprofile ../bin/raw-boxed) || { echo BUILD_FAIL; exit 1; }
export PINBENCH_WORK_DIR=$HOME/leaf/scratch PINPROFILE_WAL=2 PINPROFILE_ROWS=100000 PINPROFILE_UPDATES=200 PINPROFILE_COMMITS=60; rm -rf bx; mkdir bx; s=$SECONDS
for r in 1 2 3 4 5 6; do case $((r%3)) in 1) o="base leaf boxed";; 2) o="boxed base leaf";; 0) o="leaf boxed base";; esac; for c in $o; do bin/raw-$c writepath > bx/raw-$c-$r.csv || exit 1; done; done; tar czf bx.tgz bx; echo OK $((SECONDS-s))s
