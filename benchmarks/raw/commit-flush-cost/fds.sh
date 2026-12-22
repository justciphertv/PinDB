. ~/.cargo/env; cd ~/ct; rm -rf src-data; cp -a src src-data; cd src-data
sed -i 's/file\.sync_all()/file.sync_data()/' crates/pincore/src/file_pages.rs
sed -i 's/append_group_with_sync(group, File::sync_all)/append_group_with_sync(group, File::sync_data)/; s/record_phase(elapsed, || file\.sync_all())/record_phase(elapsed, || file.sync_data())/' crates/pincore/src/wal_tree.rs
diff -r ../src/crates crates
b(){ (cd ~/ct/$1 && CARGO_TARGET_DIR=~/ct/t-$2 CARGO_BUILD_JOBS=2 cargo build -q --release --locked -p pinprofile && cp ~/ct/t-$2/release/pinprofile ~/ct/bin/$2 && echo BUILT $2 || echo FAIL $2); }
b src base & b src-data data & wait; cd ~/ct; cp bin/base bin/same
export PINBENCH_WORK_DIR=$HOME/ct/scratch PINPROFILE_ONLY=sql_prepared_plain PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=10 PINPROFILE_COMMITS=1000
rm -rf fds; mkdir fds; s=$SECONDS
for r in $(seq 1 12); do case $((r%3)) in 1) o="base data same";; 2) o="same base data";; 0) o="data same base";; esac
for c in $o; do bin/$c writepath > fds/$c-$r.csv 2> fds/err.log || { cat fds/err.log; exit 1; }; done; done; echo OK $((SECONDS-s))s
python3 - <<'P'
import csv,statistics as S
def g(c,r,k): return next(float(x[5]) for x in csv.reader(open(f'fds/{c}-{r}.csv')) if x[4]==k)
R=range(1,13)
for k in ['wall_us_row','stmt_us_row','commit_us_row','staging','wal_append_incl_sync','wal_sync','journal','publication_write']:
  v={c:[S.median([0])and 0 or [float(x[5]) for x in csv.reader(open(f'fds/{c}-{r}.csv')) if x[4]==k][-1] for r in R] for c in ('base','same','data')}
  print(k,*(f'{c}={S.median(v[c]):.3f}' for c in v),*(f'{c}/base={S.median([a/b for a,b in zip(v[c],v["base"])]):.3f} ({sum(a<b for a,b in zip(v[c],v["base"]))}/12)' for c in ('same','data')))
P
