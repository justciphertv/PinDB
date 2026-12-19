#!/usr/bin/env python3
"""Median-of-rounds summary: summarize.py <dir> > summary.csv  (workload,keyfmt,wal,kind,name,median,rounds)"""
import sys, glob, re, statistics, collections
d = sys.argv[1]
data = collections.defaultdict(list)
for f in sorted(glob.glob(f"{d}/pw-prof-*.csv") + glob.glob(f"{d}/hist-*.csv")):
    for line in open(f):
        p = line.strip().split(",")
        if len(p) == 6:
            data[tuple(p[:5])].append(float(p[5]))
print("workload,keyfmt,wal,kind,name,median,rounds")
for k, v in sorted(data.items()):
    print(",".join(k) + f",{statistics.median(v):.4f},{len(v)}")
# plain (no instrumentation) wall times
plain = collections.defaultdict(list)
for f in sorted(glob.glob(f"{d}/pw-plain-*.csv")):
    for line in open(f):
        p = line.strip().split(",")
        if len(p) == 6 and p[3] == "scalar" and p[4] in ("wall_us_row", "allocs_row", "alloc_bytes_row", "wal_bytes_commit"):
            plain[(p[0], p[1], p[2], "plain_build", p[4])].append(float(p[5]))
for k, v in sorted(plain.items()):
    print(",".join(k) + f",{statistics.median(v):.4f},{len(v)}")
