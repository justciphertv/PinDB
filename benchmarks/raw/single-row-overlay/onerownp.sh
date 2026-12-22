export PINPROFILE_WAL=2 PINPROFILE_ROWS=100000 PINPROFILE_UPDATES=10 PINPROFILE_COMMITS=200; rm -rf np; mkdir np; s=$SECONDS
for w in native_plain sql_prepared_plain; do export PINPROFILE_ONLY=$w; for r in $(seq 1 12); do case $((r%3)) in 1) o="base cand same";; 2) o="same base cand";; 0) o="cand same base";; esac
for c in $o; do bin/raw-$c.exe writepath > np/$w-$c-$r.csv 2> np/err.log || { cat np/err.log; exit 1; }; done; done; done; echo OK $((SECONDS-s))s
