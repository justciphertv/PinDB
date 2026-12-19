"""Phase 13.6D competitive matrix: median over rounds of each run's mean ns/op, plus footprint
and WAL bytes per commit. Usage: python -I summ.py DIR ROWS"""
import csv, re, statistics, sys, pathlib
d, rows = pathlib.Path(sys.argv[1]), sys.argv[2]
configs = ["base", "kf2old", "kf1new", "kf2new", "kf2new-w2", "sq"]
work = ["insert_indexed", "insert_plain", "update_indexed", "pk_point", "unique_point",
        "prefix_eq16", "composite_eq_range", "range32", "range1024"]
data, meta = {}, {}
for f in sorted(d.glob(f"r*-{rows}-*.csv")):
    if f.name.endswith(".trials.csv"):
        continue
    config = f.stem.split("-", 2)[2]
    text = f.read_text()
    for row in csv.DictReader(l for l in text.splitlines() if l and not l.startswith("#")):
        if row["path"] in ("pindb_prepared", "sqlite_prepared"):
            data.setdefault((config, row["workload"]), []).append(float(row["ns_per_op"]))
    for key, pattern in [("footprint", r"footprint_bytes=(\d+)"),
                         ("wal_indexed", r"wal_bytes_per_commit insert_indexed=(\d+)"),
                         ("wal_plain", r"wal_bytes_per_commit insert_plain=(\d+)"),
                         ("commit_indexed", r"commit_us_median insert_indexed=(\d+)")]:
        m = re.search(pattern, text)
        if m:
            meta.setdefault((config, key), []).append(float(m.group(1)))
med = lambda v: statistics.median(v) if v else float("nan")
print("metric," + ",".join(configs))
for w in work:
    unit = 1000.0  # ns -> us
    print(f"{w}_us," + ",".join(f"{med(data.get((c, w), []))/unit:.2f}" for c in configs))
for key in ["footprint", "wal_indexed", "wal_plain", "commit_indexed"]:
    print(f"{key}," + ",".join(f"{med(meta.get((c, key), [])):.0f}" for c in configs))
