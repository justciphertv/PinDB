cd ~/onerow; cp bin/idx-base bin/idx-same; rm -rf ins; mkdir ins; export PINBENCH_WORK_DIR=$HOME/onerow/scratch; s=$SECONDS
F="--key-format 2 --row-format 3 --wal 2 --rows 100000 --ops 1 --trials 3 --update-ops 1 --insert-batches 300 --cache-mib 16"
for r in $(seq 1 12); do case $((r%3)) in 1) o="base cand same";; 2) o="same base cand";; 0) o="cand same base";; esac
for c in $o; do bin/idx-$c $F > ins/e2e-$c-$r.csv 2> ins/$c-$r.log || { tail ins/$c-$r.log; exit 1; }; done; done; tar czf ins.tgz ins; echo INS_OK $((SECONDS-s))s
