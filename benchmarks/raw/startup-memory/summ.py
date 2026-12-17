"""Summarize pinprofile startup CSVs: clean-open percentiles per size, dirty-open scaling."""
import csv, statistics, sys

def pct(v, q):
    v = sorted(v); i = min(len(v) - 1, max(0, round(q * (len(v) - 1))))
    return v[i]

rows = []
for path in sys.argv[1:]:
    with open(path, encoding='utf-8') as f:
        lines = [l for l in f if not l.startswith('#')]
    head = lines[0]
    if not head.startswith('rows,kind'):
        continue
    for r in csv.DictReader([head] + [l for l in lines[1:] if l[:1].isdigit() and (',clean,' in l or ',dirty,' in l)]):
        rows.append(r)
sizes = sorted({int(r['rows']) for r in rows})
print('rows,kind,n,open_p50_ms,open_p95_ms,open_p99_ms,tree_open_p50_ms,wal_inspect_p50,replay_p50,page_scan_p50,tree_validate_p50,page_slots,idle_heap,first_read_p50_us,shutdown_p50_ms,db_bytes,load_s,seq_read_p50_ms')
for s in sizes:
    for kind in ('clean', 'dirty'):
        g = [r for r in rows if int(r['rows']) == s and r['kind'] == kind]
        if not g: continue
        f = lambda k: [float(r[k]) for r in g]
        o = f('open_ms')
        print(','.join(str(x) for x in [s, kind, len(g), f"{pct(o,.5):.2f}", f"{pct(o,.95):.2f}", f"{pct(o,.99):.2f}",
            f"{statistics.median(f('tree_open_ms')):.2f}", f"{statistics.median(f('wal_inspect_ms')):.2f}",
            f"{statistics.median(f('replay_ms')):.2f}", f"{statistics.median(f('page_scan_ms')):.2f}",
            f"{statistics.median(f('tree_validate_ms')):.2f}", g[0]['page_slots'], g[0]['idle_heap'],
            f"{statistics.median(f('first_read_us')):.1f}", f"{statistics.median(f('shutdown_ms')):.2f}",
            g[-1]['db_bytes'], g[0]['load_s'], f"{statistics.median(f('seq_read_ms')):.2f}"]))
print()
print('rows,trial,replayed_batches,replay_ms,wal_inspect_ms,open_ms,db_bytes')
for r in rows:
    if r['kind'] == 'dirty' and int(r['trial']) in (0, 4, 9, 19):
        print(','.join([r['rows'], r['trial'], r['replayed_batches'], r['replay_ms'], r['wal_inspect_ms'], r['open_ms'], r['db_bytes']]))
