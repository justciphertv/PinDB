"""Median ns/op per (tool, workload, path, build) over rounds; prints a wide table."""
import csv, glob, os, statistics, sys
E = os.path.dirname(os.path.abspath(__file__))
data = {}
for path in glob.glob(os.path.join(glob.escape(E), '*-r*-*.csv')):
    tool, rnd, build = os.path.basename(path)[:-4].split('-')
    with open(path, encoding='utf-8') as f:
        lines = [l for l in f if not l.startswith('#')]
    for r in csv.DictReader(lines):
        data.setdefault((tool, r['workload'], r['path'], build), []).append(float(r['ns_per_op']))
print('tool,workload,path,build,rounds,median_ns,min_ns,max_ns')
for k in sorted(data):
    v = data[k]
    print(f"{k[0]},{k[1]},{k[2]},{k[3]},{len(v)},{statistics.median(v):.1f},{min(v):.1f},{max(v):.1f}")
