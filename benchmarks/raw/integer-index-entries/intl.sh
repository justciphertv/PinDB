# usage: inew.sh <out> <rounds> <rows> <ops> <cache MiB>; base, identical copy and new decoder, all six orders.
cd "$(dirname "$0")" || exit 1; O=$1 n=$2; mkdir -p $O
P=("ibase isame inew" "inew ibase isame" "isame inew ibase" "ibase inew isame" "isame ibase inew" "inew isame ibase")
for r in $(seq 1 $n); do for e in ${P[$(((r-1)%6))]}; do f=$O/$3-$5-$e-$r
 bin/$e --rows $3 --ops $4 --trials 2 --update-ops 1 --insert-batches 1 --cache-mib $5 --key-format 2 --row-format 3 --wal 2 > $f.csv 2> $f.log || { echo "FAIL $f"; exit 1; }
done; done; echo "DEC_DONE $3 $5"
