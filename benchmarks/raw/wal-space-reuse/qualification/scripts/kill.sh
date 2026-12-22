# usage: kill.sh <cycles> <first seed> <seeds>; process kills with WAL reuse on, both record revisions; 1 MiB checkpoints
cd "$(dirname "$0")"; mkdir -p kl; P=$(ls bin/pinpower*)
for i in $(seq 0 $(($3-1))); do s=$(($2+i)); for w in v1 v2; do ( d=kl/$w-$s; mkdir $d || exit 1; $P init --db $d/db > $d/log 2>&1
$P kill-cycles --db $d/db --ledger $d/ledger --cycles $1 --min-ms 400 --max-ms 1500 --seed $s --checkpoint-mib 1 --wal $w --wal-reuse >> $d/log 2>&1; r=$?
echo "$w $s rc $r cycles $(grep -c '^cycle=' $d/log) torn $(grep '^cycle=' $d/log | grep -vc strict-ok) $(tail -n 1 $d/log)"; grep -m1 FAIL $d/log ) & done; done; wait; echo KILL_DONE
