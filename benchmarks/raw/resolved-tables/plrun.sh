cd ~/plain; rm -rf out; mkdir -p out; export PINBENCH_WORK_DIR=$HOME/plain/scratch
e(){ bin/idx-$1 --rows 100000 --ops 100 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > out/e2e-$1-$2.csv 2> out/e2e-$1-$2.log || exit 1; }
p(){ PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=300 PINPROFILE_COMMITS=40 bin/prof-$1 writepath > out/prof-$1-$2.csv || exit 1; }
s=$SECONDS
for r in 1 2 3 4 5 6 7 8; do o="base memo"; [ $((r%2)) = 0 ] && o="memo base"; for c in $o; do e $c $r; done; done
echo e2e $((SECONDS-s))s
for r in 1 2 3 4 5 6; do o="base memo"; [ $((r%2)) = 0 ] && o="memo base"; for c in $o; do p $c $r; done; done
tar czf out.tgz out; echo RUN_OK $((SECONDS-s))s
