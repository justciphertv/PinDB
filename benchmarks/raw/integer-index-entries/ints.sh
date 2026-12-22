# usage: ints.sh <rounds>; paired reads before and after the integer entry decoder, all six orders, 100k rows, 16 MiB.
# Expects bin/{ibase,isame,inew} and PINBENCH_WORK_DIR.
cd "$(dirname "$0")" || exit 1; mkdir -p m "$PINBENCH_WORK_DIR"
P=("ibase isame inew" "inew ibase isame" "isame inew ibase" "ibase inew isame" "isame ibase inew" "inew isame ibase")
for r in $(seq 1 $1); do for e in ${P[$(((r-1)%6))]}; do f=m/100000-16-$e-$r
 bin/$e --rows 100000 --ops 10000 --trials 3 --update-ops 1 --insert-batches 1 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > $f.csv 2> $f.log || { echo "FAIL $f"; exit 1; }
done; done; echo INTS_DONE
