cd ~/leaf; rm -rf out; mkdir out; export PINBENCH_WORK_DIR=$HOME/leaf/scratch; s=$SECONDS
for r in 1 2 3 4 5 6 7 8; do o="base leaf"; [ $((r%2)) = 0 ] && o="leaf base"; for c in $o; do
bin/idx-$c --rows 100000 --ops 100 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > out/e2e-$c-$r.csv 2> out/e2e-$c-$r.log || exit 1
PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=300 PINPROFILE_COMMITS=40 bin/raw-$c writepath > out/raw-$c-$r.csv || exit 1
done; done; tar czf out.tgz out; echo RUN_OK $((SECONDS-s))s
