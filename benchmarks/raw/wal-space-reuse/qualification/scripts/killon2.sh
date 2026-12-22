# usage: killon.sh <cycles> <seed>; kill cycles for each record revision with reuse on and off, continuing past
# a torn last record only when `verify` repairs it and finds every acknowledged commit.
cd "$(dirname "$0")"; mkdir -p kc2; P=bin/pinpower
one() { w=$1 m=$2 n=$3 s=$4; d=kc2/$w-$m; mkdir $d || exit 1; f=; [ $m = on ] && f=--wal-reuse
$P init --db $d/db > $d/log 2>&1; done=0; torn=0
while [ $done -lt $n ]; do
 $P kill-cycles --db $d/db --ledger $d/ledger --cycles $((n-done)) --min-ms 800 --max-ms 1500 --seed $s --checkpoint-mib 1 --wal $w $f > $d/part 2>&1; r=$?
 cat $d/part >> $d/log; done=$((done+$(grep -c '^cycle=' $d/part))); s=$((s+1000))
 [ $r = 0 ] && continue
 grep -q 'strict reopen failed (incomplete WAL record' $d/part || { echo "$w $m STOP after $done: $(grep -m1 FAIL $d/part)"; return; }
 torn=$((torn+1)); $P verify --db $d/db --ledger $d/ledger > $d/ver 2>&1; r=$?; cat $d/ver >> $d/log
 [ $r = 0 ] && grep -q tail-repaired $d/ver || { echo "$w $m REPAIR_FAIL after $done"; return; }
done; echo "$w $m cycles $done torn-and-repaired $torn $(grep -o 'acked_total=[0-9]*' $d/log | tail -n 1)"; }
one v2 off $1 $2; echo KILLON_DONE
