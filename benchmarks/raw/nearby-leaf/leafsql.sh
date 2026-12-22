cd ~/leaf; cp ~/plain/bin/sql bin/sql; rm -rf sql; mkdir sql; export PINBENCH_WORK_DIR=$HOME/leaf/scratch; s=$SECONDS
F="--rows 100000 --ops 200 --trials 3 --update-ops 300 --insert-batches 40 --cache-mib 16"
x(){ if [ $1 = sql ]; then bin/sql --checkpoint-frames 8168 $F > sql/e2e-sql-$2.csv 2> sql/sql-$2.log; else bin/idx-$1 --key-format 2 --row-format 3 --wal 2 $F > sql/e2e-$1-$2.csv 2> sql/$1-$2.log; fi || exit 1; }
for r in 1 2 3 4 5 6; do case $r in 1) o="sql base leaf";; 2) o="leaf base sql";; 3) o="base leaf sql";; 4) o="sql leaf base";; 5) o="leaf sql base";; 6) o="base sql leaf";; esac; for c in $o; do x $c $r; done; done
tar czf sql.tgz sql; echo SQL_OK $((SECONDS-s))s
