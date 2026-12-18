#!/bin/bash
E=D:/pindb-build/evidence/p136b
B=$E/pinprofile-walproto4.exe
PINBENCH_WORK_DIR='D:\pindb-build\evidence\p136b\r100k' PINPROFILE_ROWS=100000 PINPROFILE_COMMITS=40 $B walproto > $E/final-100k.csv 2> $E/final-100k.err; echo "f100k rc=$?" >> $E/status2.txt
PINBENCH_WORK_DIR='D:\pindb-build\evidence\p136b\r1m' PINPROFILE_ROWS=1000000 PINPROFILE_COMMITS=40 PINPROFILE_WORKLOADS=sql_indexed,sql_plain $B walproto > $E/final-1m-sql.csv 2> $E/final-1m-sql.err; echo "f1m rc=$?" >> $E/status2.txt
python -I $E/sqlite/walbytes.py 'D:\pindb-build\evidence\p136b\sqlite1m' 1000000 > $E/sqlite/walbytes-1m.csv 2>&1; echo "s1m rc=$?" >> $E/status2.txt
echo RUNDONE >> $E/status2.txt
