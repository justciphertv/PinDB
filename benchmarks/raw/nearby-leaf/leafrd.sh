cd ~/leaf; cp bin/idx-base bin/idx-same; cp ~/plain/bin/idx-base bin/idx-old; export PINBENCH_WORK_DIR=$HOME/leaf/scratch
s=$SECONDS; uptime; head -1 /proc/stat; rm -rf rd wr; mkdir rd wr
F="--rows 100000 --trials 3 --cache-mib 16 --key-format 2 --row-format 3 --wal 2"
for r in 1 2 3 4 5 6 7 8; do case $((r%4)) in 1) o="base leaf same old";; 2) o="old same leaf base";; 3) o="leaf old base same";; 0) o="same base old leaf";; esac
for c in $o; do bin/idx-$c $F --ops 3000 --update-ops 5 --insert-batches 2 > rd/e2e-$c-$r.csv 2> rd/e2e-$c-$r.log || exit 1
bin/idx-$c $F --ops 10 --update-ops 600 --insert-batches 40 > wr/e2e-$c-$r.csv 2> wr/e2e-$c-$r.log || exit 1; done; done
head -1 /proc/stat; uptime; tar czf rdwr.tgz rd wr; echo OK $((SECONDS-s))s
