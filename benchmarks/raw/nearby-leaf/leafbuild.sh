. ~/.cargo/env; mkdir -p ~/leaf/bin ~/leaf/scratch; cd ~/leaf || exit 1
rm -rf base leaf; mkdir base leaf
for d in base leaf; do tar xzf ~/qual-5a88728/src.tar.gz -C $d || exit 1; find $d -name '*.rs' -exec sed -i 's/\r$//' {} +; done
(cd leaf && tr -d '\r' < ~/leaf.patch | patch -p1 --binary -s) || { echo PATCH_FAIL; exit 1; }
[ -d t-base ] || cp -r ~/plain/t-memo t-base; [ -d t-leaf ] || cp -r ~/plain/t-memo t-leaf
b(){ (cd ~/leaf/$1; export CARGO_TARGET_DIR=~/leaf/t-$1; touch crates/*/src/*.rs; cargo build -q --release --locked -p pinprofile --features pincore/staging-profile && cp $CARGO_TARGET_DIR/release/pinprofile ../bin/prof-$1 && cargo build -q --release --locked -p pinprofile && cp $CARGO_TARGET_DIR/release/pinprofile ../bin/raw-$1 && cargo build -q --release --locked -p pinsql --example idxbench && cp $CARGO_TARGET_DIR/release/examples/idxbench ../bin/idx-$1 && echo BUILT $1 || echo FAIL $1); }
b base & b leaf & wait; md5sum bin/*
