cd ~/leaf; cp bin/idx-leaf bin/idx-leaf2; export PINBENCH_WORK_DIR=$HOME/leaf/scratch; s=$SECONDS; rm -rf rd2; mkdir rd2
r=0; while [ $r -lt 12 ]; do r=$((r+1)); case $((r%4)) in 1) o="base leaf same leaf2";; 2) o="leaf2 same leaf base";; 3) o="leaf base leaf2 same";; 0) o="same leaf2 base leaf";; esac
for c in $o; do taskset -c 2,3 bin/idx-$c --rows 100000 --trials 1 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 --ops 3000 --update-ops 5 --insert-batches 2 > rd2/e2e-$c-$r.csv 2>/dev/null || exit 1; done; done
tar czf rd2.tgz rd2; echo OK $((SECONDS-s))s
