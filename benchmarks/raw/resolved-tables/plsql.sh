cd ~/plain; [ -x bin/sql ] || gcc -O3 -DPINBENCH_SQLITE_AMALGAMATION -I$HOME/sq base/benchmarks/sqlite-idxbench.c ~/sq/sqlite3.c -o bin/sql -lpthread -ldl -lm || exit 1; s=$SECONDS
rm -rf sql; mkdir sql; export PINBENCH_WORK_DIR=$HOME/plain/scratch
F="--rows 100000 --ops 1000 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16"
x(){ if [ $1 = sql ]; then bin/sql --checkpoint-frames 8168 $F > sql/sql-$2.csv 2> sql/sql-$2.log; else bin/idx-$1 --key-format 2 --row-format 3 --wal 2 $F > sql/$1-$2.csv 2> sql/$1-$2.log; fi || exit 1; }
for r in 1 2 3 4 5 6; do case $r in 1) o="sql base memo";; 2) o="memo base sql";; 3) o="base memo sql";; 4) o="sql memo base";; 5) o="memo sql base";; 6) o="base sql memo";; esac; for c in $o; do x $c $r; done; done
tar czf sql.tgz sql; echo SQL_OK $((SECONDS-s))
