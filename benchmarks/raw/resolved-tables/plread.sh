cd ~/plain; rm -rf rd; mkdir rd; export PINBENCH_WORK_DIR=$HOME/plain/scratch
for r in 1 2 3 4 5 6 7 8; do o="base memo"; [ $((r%2)) = 0 ] && o="memo base"; for c in $o; do bin/idx-$c --rows 100000 --ops 3000 --trials 3 --update-ops 5 --insert-batches 2 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > rd/e2e-$c-$r.csv 2> rd/e2e-$c-$r.log || exit 1; done; done
tar czf rd.tgz rd; echo RD_OK $SECONDS
