"""Stage 5B: median over rounds per (mix, workers, build) for the key columns."""
import csv, glob, os, re, statistics
E = os.path.dirname(os.path.abspath(__file__))
cols = ['reads_per_s','commits_per_s','read_p50_us','read_p95_us','read_p99_us','read_p999_us','commit_p50_us','commit_p99_us',
        'gate_wait_p99_us','gate_wait_max_us','load_retries','locked_loads','wal_sync_p50_us','wal_sync_p99_us','wal_bytes']
data, ckpt = {}, {}
for path in glob.glob(os.path.join(glob.escape(E), 'r*-*.csv')):
    m = re.match(r'r(\d+)-(.+)\.csv', os.path.basename(path)); build = m.group(2)
    with open(path, encoding='utf-8') as f:
        lines = f.readlines()
    for l in lines:
        c = re.match(r'# checkpoint (\S+) (\d+) ms=([\d.]+)', l)
        if c: ckpt.setdefault((c.group(1), int(c.group(2)), build), []).append(float(c.group(3)))
    body = [l for l in lines if not l.startswith('#')]
    for r in csv.DictReader(body):
        data.setdefault((r['mix'], int(r['workers']), build), []).append(r)
print('mix,workers,build,rounds,' + ','.join(cols) + ',checkpoint_ms')
order = {'read': 0, 'mixed': 1, 'writeheavy': 2, 'write': 3}
for k in sorted(data, key=lambda k: (order.get(k[0], 9), k[1], k[2])):
    g = data[k]
    med = [statistics.median(float(r[c]) for r in g) for c in cols]
    ck = statistics.median(ckpt.get(k, [0]))
    print(f"{k[0]},{k[1]},{k[2]},{len(g)}," + ','.join(f"{v:.1f}" for v in med) + f",{ck:.1f}")
