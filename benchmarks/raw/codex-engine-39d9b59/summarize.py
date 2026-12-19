"""Validate the staged idxbench pairs; summarize each process's trial medians."""
from __future__ import annotations

import csv
from pathlib import Path
from statistics import median
import sys

root = Path(__file__).resolve().parent / 'nvme'
workloads = dict(pk_point=10_000, unique_point=10_000, prefix_eq16=10_000,
                 composite_eq_range=10_000, range32=10_000, range1024=1000,
                 update_indexed=50, insert_indexed=3, insert_plain=3)
output = csv.writer(sys.stdout, lineterminator='\n')
output.writerow(('round', 'workload', 'path', 'ops_per_trial', 'mean_us', 'p50_us', 'p99_us', 'ops_per_s'))
for rnd in ('r1', 'r2'):
    for engine, paths in (('pindb', {'pindb_prepared', 'pindb_visit_ref'}), ('sqlite', {'sqlite_prepared'})):
        data = (root / f'{rnd}-{engine}.csv').read_text(encoding='utf-8')
        assert '# rows=1000000 trials=3 ops=10000 update_ops=50 insert_batches=3x500' in data, (rnd, engine)
        assert 'cache_mib=16' in data, (rnd, engine)
        assert (engine != 'sqlite' or '# sqlite=3.55.0 ' in data), rnd
        rows = list(csv.DictReader(line for line in data.splitlines() if not line.startswith('#')))
        trials = {}
        for line in (root / f'{rnd}-{engine}.stderr').read_text(encoding='utf-8').splitlines():
            if not line.startswith('trial,') or line.startswith('trial,workload,'):
                continue
            _, name, path, trial, ops, *metrics = next(csv.reader([line]))
            runs = trials.setdefault((name, path), {})
            assert trial not in runs, (rnd, name, path, trial)
            runs[trial] = (int(ops), *(float(value) for value in metrics))
        verified = set()
        for row in rows:
            name, path = row['workload'], row['path']
            if path not in paths:
                continue
            count = workloads[name]
            assert int(row['rows']) == 1_000_000 and int(row['ops']) == count, row
            assert (name, path) not in verified, (rnd, name, path)
            verified.add((name, path))
            group = trials[name, path]
            assert len(group) == 3 and all(r[0] == count for r in group.values()), (rnd, name, path, group)
            times = [median(v[i] for v in group.values()) for i in range(1, 4)]
            rate = '' if name.startswith('insert_') else f'{1e9 / times[0]:.1f}'
            output.writerow((rnd, name, path, count, *(f'{x / 1000:.4f}' for x in times), rate))
        read_paths = {(name, path) for name in list(workloads)[:6] for path in paths}
        assert read_paths <= verified, (rnd, engine, read_paths - verified)
