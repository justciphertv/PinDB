# usage: fuzz.sh <seconds> <first seed> <workers>; stale-byte fuzzing of reused WAL space, one process per seed
cd "$(dirname "$0")"; mkdir -p fz
for i in $(seq 0 $(($3-1))); do s=$(($2+i)); (bin/pinfuzz* --target wal_reuse --seconds $1 --seed $s --out fz/out-$s > fz/$s.log 2>&1; echo "seed $s rc $? $(tail -n 1 fz/$s.log)") & done; wait
ls fz/out-* 2>/dev/null | head; echo FUZZ_DONE
