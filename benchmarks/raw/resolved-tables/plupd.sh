cd ~/plain; rm -rf upd; mkdir upd; export PINBENCH_WORK_DIR=$HOME/plain/scratch
for r in 1 2 3 4 5 6 7 8; do o="base memo"; [ $((r%2)) = 0 ] && o="memo base"; for c in $o; do bin/idx-$c --rows 100000 --ops 10 --trials 3 --update-ops 1500 --insert-batches 20 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > upd/e2e-$c-$r.csv 2> upd/e2e-$c-$r.log || exit 1; done; done
tar czf upd.tgz upd; echo UPD_OK $SECONDS
