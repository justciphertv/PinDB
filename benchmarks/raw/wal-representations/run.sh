#!/bin/bash
E=D:/pindb-build/evidence/p136b
B=$E/pinprofile-walproto.exe
cp D:/pindb-build/target/release/pinprofile.exe $B || exit 1
df -h /c /d > $E/disk.txt
PINBENCH_WORK_DIR='D:\pindb-build\evidence\p136b\w100k' PINPROFILE_ROWS=100000 PINPROFILE_COMMITS=40 PINPROFILE_DUMP=1 $B walproto > $E/walproto-100k.csv 2> $E/walproto-100k.err
echo "100k rc=$?" >> $E/status.txt
PINBENCH_WORK_DIR='D:\pindb-build\evidence\p136b\w1m' PINPROFILE_ROWS=1000000 PINPROFILE_COMMITS=40 $B walproto > $E/walproto-1m.csv 2> $E/walproto-1m.err
echo "1m rc=$?" >> $E/status.txt
echo RUNDONE >> $E/status.txt
