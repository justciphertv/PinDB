. ~/.cargo/env; cd ~/leaf || exit 1
b(){ cp ~/writepath.rs $1/crates/pinprofile/src/writepath.rs; (cd $1; CARGO_TARGET_DIR=~/leaf/t-$1 cargo build -q --release --locked -p pinprofile && cp ~/leaf/t-$1/release/pinprofile ../bin/raw-$1 && echo BUILT $1 || echo FAIL $1); }
b base & b leaf & wait; cp bin/raw-base bin/raw-same
export PINBENCH_WORK_DIR=$HOME/leaf/scratch PINPROFILE_WAL=2 PINPROFILE_ROWS=100000 PINPROFILE_UPDATES=200 PINPROFILE_COMMITS=60; rm -rf wp; mkdir wp; s=$SECONDS
for r in 1 2 3 4 5 6 7 8 9; do case $((r%3)) in 1) o="base leaf same";; 2) o="same base leaf";; 0) o="leaf same base";; esac; for c in $o; do bin/raw-$c writepath > wp/raw-$c-$r.csv || exit 1; done; done
tar czf wp.tgz wp; echo OK $((SECONDS-s))s
