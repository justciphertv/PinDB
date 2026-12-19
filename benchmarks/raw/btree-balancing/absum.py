"""Balancing ablation: median of 3 rounds per (workload, build); fill and counts are deterministic."""
import csv, statistics, sys, pathlib
d = pathlib.Path(sys.argv[1])
builds = ["base2", "nohyst", "no3way", "b3"]
rows = {}
for r in (1, 2, 3):
    for b in builds:
        f = d / f"ab-{r}-{b}.csv"
        for row in csv.DictReader(l for l in f.read_text().splitlines() if l and not l.startswith("#")):
            rows.setdefault((row["workload"], b), []).append(row)
cols = ["leaf_fill", "nonroot_interior_fill", "leaf_pages", "splits_per_1k_inserts", "three_way_per_1k_inserts",
        "redistributions_per_1k_inserts", "merges_per_1k_deletes", "wal_bytes_per_insert", "commit_ms"]
print("workload,build," + ",".join(cols))
for w in ["sequential", "random", "clustered", "interleaved", "varlen", "churn"]:
    for b in builds:
        rs = rows[(w, b)]
        out = []
        for c in cols:
            vals = [r[c] for r in rs]
            if c in ("wal_bytes_per_insert", "commit_ms"):
                out.append(f"{statistics.median(float(v) for v in vals):.1f}")
            else:
                out.append(vals[0])
        print(f"{w},{b}," + ",".join(out))
