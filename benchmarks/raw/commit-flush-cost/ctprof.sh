. ~/.cargo/env; mkdir -p ~/ct/src ~/ct/bin ~/ct/scratch; cd ~/ct/src && tar xzf ~/ct-c8e8fe7.tgz && find . -name '*.rs' -exec touch {} +
python3 - <<'P'
p='crates/pinprofile/src/writepath.rs';t=open(p,newline='').read().replace('\r\n','\n')
a='''    mut one: impl FnMut() -> BenchResult<(u64, u64)>,
) -> BenchResult<()> {
'''
assert t.count(a)==1
open(p,'w').write(t.replace(a,a+'    if std::env::var("PINPROFILE_ONLY").is_ok_and(|only| only != workload) { return Ok(()); }\n'))
P
export CARGO_TARGET_DIR=~/ct/t-fp RUSTFLAGS="-C force-frame-pointers=yes -C debuginfo=1"
cargo build -q --release --locked -p pinprofile || exit 1
cp ~/ct/t-fp/release/pinprofile ~/ct/bin/fp; cd ~/ct
P=/usr/lib/linux-tools/6.8.0-155-generic/perf
export PINBENCH_WORK_DIR=$HOME/ct/scratch PINPROFILE_ONLY=sql_prepared_plain PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=10 PINPROFILE_COMMITS=1500
bin/fp writepath > plain.csv 2> plain.err || { cat plain.err; exit 1; }; cat plain.csv; rm -rf scratch/*
timeout 120 sudo -E $P record -e cpu-clock -F 4000 -g -o fp.data bin/fp writepath > /dev/null 2> fp.err; cat fp.err; grep -q ^Error fp.err && exit 1
echo ==== commit self
sudo $P report -i fp.data --comm pincore-transac --no-children -g none --percent-limit 0.4 --stdio 2>/dev/null | grep -v '^#' | grep . | cut -c1-190 | head -50
echo ==== commit children
sudo $P report -i fp.data --comm pincore-transac --children -g none --percent-limit 0.8 --stdio 2>/dev/null | grep -v '^#' | grep . | cut -c1-190 | head -90
echo ==== comm
sudo $P report -i fp.data --sort comm -g none --stdio 2>/dev/null | grep -v '^#' | grep .
