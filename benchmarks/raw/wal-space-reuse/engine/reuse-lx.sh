# Linux: exhaustive reuse tests, whole suite with reuse on, and one mutation per safety rule
cd ~/reuse && rm -rf src && mkdir src && tar xzf reuse-src.tgz -C src; . ~/.cargo/env 2>/dev/null
export TMPDIR=/dev/shm/r; mkdir -p $TMPDIR
F=crates/pincore/src
variant(){ rm -rf $1; cp -r src $1; }
variant on; sed -i 's/reuse_wal_space: false,/reuse_wal_space: true,/' on/$F/database.rs; sed -i 's/            reuse: None,/            reuse: Some(72 << 20),/' on/$F/wal_tree.rs
variant m1; perl -0pi -e 's/read < record.len\(\) \|\| !salt.unseal_header\(&mut record\) \{\n\s*self.incomplete_tail = true;/read < record.len() || !salt.unseal_header(&mut record) {/' m1/$F/wal_file.rs
variant m2; sed -i 's/crc32c_extend(crc32c_extend(0, &self.0\[..8\]), bytes)/crc32c_extend(0, bytes)/; s/crc32c_extend(crc32c_extend(0, &self.0\[8..\]), bytes)/crc32c_extend(0, bytes)/' m2/$F/wal_salt.rs
variant m3; perl -0pi -e 's/if read < length \|\| !salt.unseal_body\(&mut record\) \{/if read < length || { let _ = salt.unseal_body(&mut record); false } {/' m3/$F/wal_file.rs
for v in src on m1 m2 m3; do cmp -s src/$F/wal_file.rs $v/$F/wal_file.rs && cmp -s src/$F/wal_salt.rs $v/$F/wal_salt.rs && cmp -s src/$F/database.rs $v/$F/database.rs && [ $v != src ] && echo "MUTATION $v DID NOT APPLY"
 ( cd $v; CARGO_TARGET_DIR=~/reuse/t-$v cargo test --offline -p pincore --lib --no-run > ../$v.build 2>&1 || { echo "build $v failed"; tail -30 ../$v.build; } ) ; done
exe(){ ls -t t-$1/debug/deps/pincore-* | grep -v '\.d$' | head -1; }
( s=$(date +%s); PINDB_WAL_REUSE_EXHAUSTIVE=1 timeout 500 $(exe src) crash_matrix::reuse > src.log 2>&1; echo "exhaustive rc $? $(( $(date +%s)-s ))s"; tail -4 src.log ) 
timeout 400 $(exe on) > on.log 2>&1; echo "all lib tests, reuse on: rc $?"; grep -E "^test result|^    [a-z_:]+[a-z0-9_]+$|panicked" on.log | sort -u | head -60
for m in m1 m2 m3; do timeout 200 $(exe $m) crash_matrix::reuse > $m.log 2>&1; echo "mutation $m rc $?"; grep -E "^test .*FAILED" $m.log; done
