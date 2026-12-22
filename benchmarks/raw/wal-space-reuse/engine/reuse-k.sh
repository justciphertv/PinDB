cd ~/reuse; rm -rf kill; mkdir kill; i=0
for w in v1 v2; do for seed in 11 12; do i=$((i+1)); ( d=kill/$w-$seed; mkdir $d; bin/power-cand init --db $d/db > $d/log 2>&1 || true
timeout 100 bin/power-cand kill-cycles --db $d/db --ledger $d/ledger --cycles 30 --min-ms 100 --max-ms 900 --seed $seed --checkpoint-mib 1 --wal $w --wal-reuse >> $d/log 2>&1; echo "kill $w $seed rc $? $(tail -n 1 $d/log)"; grep -m2 -iE "fail|error" $d/log ) & done; done; wait
ls -la kill/v1-11/db; for f in kill/v1-11/db/*; do echo "$f $(head -c 6 $f | od -An -c)"; done
cp -r kill/v1-11 kill/old; md5sum kill/old/db/* > kill/before.md5
bin/power-base verify --db kill/old/db --ledger kill/old/ledger --cycles 1; echo "old build rc $?"; md5sum -c --quiet kill/before.md5 && echo "old build changed nothing"
