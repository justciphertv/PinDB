# usage: killon.sh <cycles> <seed>; kill cycles for each record revision with reuse on and off, continuing past
# a torn last record only when `verify` repairs it and finds every acknowledged commit.
cd "$(dirname "$0")"; mkdir -p kc; P=bin/pinpower
one() { w=$1 m=$2 n=$3 s=$4; d=kc/$w-$m; mkdir $d || exit 1; f=; [ $m = on ] && f=--wal-reuse
$P init --db $d/db > $d/log 2>&1; done=0; torn=0
while [ $done -lt $n ]; do
 $P kill-cycles --db $d/db --ledger $d/ledger --cycles $((n-done)) --min-ms 400 --max-ms 1500 --seed $s --checkpoint-mib 1 --wal $w $f > $d/part 2>&1; r=$?
 cat $d/part >> $d/log; done=$((done+$(grep -c '^cycle=' $d/part))); s=$((s+1000))
 [ $r = 0 ] && continue
 grep -q 'strict reopen failed (incomplete WAL record' $d/part || { echo "$w $m STOP after $done: $(grep -m1 FAIL $d/part)"; return; }
 torn=$((torn+1)); $P verify --db $d/db --ledger $d/ledger > $d/ver 2>&1; r=$?; cat $d/ver >> $d/log
 [ $r = 0 ] && grep -q tail-repaired $d/ver || { echo "$w $m REPAIR_FAIL after $done"; return; }
done; echo "$w $m cycles $done torn-and-repaired $torn $(grep -o 'acked_total=[0-9]*' $d/log | tail -n 1)"; }
for w in v1 v2; do for m in on off; do one $w $m $1 $2 & done; done; wait; echo KILLON_DONE
