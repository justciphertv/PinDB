. ~/.cargo/env; cd ~/ct; rm -rf src-alloc; cp -a src src-alloc; cd src-alloc
sed -i 's/\r$//' crates/pincore/src/write_back.rs ~/alloc.patch; patch -p1 < ~/alloc.patch || exit 1
CARGO_TARGET_DIR=~/ct/t-data CARGO_BUILD_JOBS=4 cargo build -q --release --locked -p pinprofile || exit 1
cp ~/ct/t-data/release/pinprofile ~/ct/bin/alloc; cd ~/ct
export PINBENCH_WORK_DIR=$HOME/ct/scratch PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=10 PINPROFILE_COMMITS=600
rm -rf al; mkdir al; s=$SECONDS
for w in sql_prepared_plain sql_prepared_indexed; do export PINPROFILE_ONLY=$w
for r in $(seq 1 9); do case $((r%3)) in 1) o="base alloc same";; 2) o="same base alloc";; 0) o="alloc same base";; esac
for c in $o; do bin/$c writepath > al/$w-$c-$r.csv 2> al/err.log || { cat al/err.log; exit 1; }; done; done; done; echo OK $((SECONDS-s))s
python3 - <<'P'
import csv,statistics as S
R=range(1,10)
for w in ('sql_prepared_plain','sql_prepared_indexed'):
 for k in ['wall_us_row','stmt_us_row','commit_us_row','allocs_row','wal_bytes_commit','staging','history_capture','wal_append_incl_sync','journal','publication_write']:
  v={c:[[float(x[5]) for x in csv.reader(open(f'al/{w}-{c}-{r}.csv')) if x[4]==k][-1] for r in R] for c in ('base','same','alloc')}
  print(w[13:],k,*(f'{c}={S.median(v[c]):.3f}' for c in v),*(f'{c}/base={S.median([a/b for a,b in zip(v[c],v["base"])]):.3f} ({sum(a<b for a,b in zip(v[c],v["base"]))}/9)' for c in ('same','alloc')))
P
