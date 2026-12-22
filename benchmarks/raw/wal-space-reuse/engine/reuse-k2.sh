cd ~/reuse; cp -r kill/v2-12 kill/torn; tail -n 5 kill/torn/log
bin/power-cand verify --db kill/torn/db --ledger kill/torn/ledger --cycles 3
rm -rf k2; mkdir k2
run(){ d=k2/$1; shift; mkdir $d; bin/power-cand init --db $d/db > $d/log 2>&1; timeout 85 bin/power-cand kill-cycles --db $d/db --ledger $d/ledger --cycles 60 --min-ms 60 --max-ms 500 --checkpoint-mib 1 "$@" >> $d/log 2>&1; echo "$d rc $? cycles $(grep -c -i cycle $d/log) $(grep -m1 FAIL $d/log)"; [ -e $d/ledger ] && bin/power-cand verify --db $d/db --ledger $d/ledger --cycles 1 | tail -n 3 | tr '\n' ' '; echo; }
for s in 12 13 14; do run off-v2-$s --wal v2 --seed $s & run on-v2-$s --wal v2 --seed $s --wal-reuse & done; wait
for s in 15 16 17; do run off-v1-$s --wal v1 --seed $s & run on-v1-$s --wal v1 --seed $s --wal-reuse & done; wait
