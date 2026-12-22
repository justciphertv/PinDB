A=/d/pindb-build/astra; cd $A; rm -rf plain-win; mkdir -p plain-win; export PINBENCH_WORK_DIR=C:/Users/ciphe/AppData/Local/Temp/pindb-plain; mkdir -p $PINBENCH_WORK_DIR
s=$SECONDS
e(){ plain-bin/idx-$1.exe --rows 100000 --ops 100 --trials 3 --update-ops 150 --insert-batches 20 --cache-mib 16 --key-format 2 --row-format 3 --wal 2 > plain-win/e2e-$1-$2.csv 2> plain-win/e2e-$1-$2.log || exit 1; }
p(){ PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=150 PINPROFILE_COMMITS=40 plain-bin/prof-$1.exe writepath > plain-win/prof-$1-$2.csv || exit 1; }
for r in 1 2 3 4 5 6; do o="base memo"; [ $((r%2)) = 0 ] && o="memo base"; for c in $o; do e $c $r; p $c $r; done; done; echo WRUN_OK $((SECONDS-s))s
