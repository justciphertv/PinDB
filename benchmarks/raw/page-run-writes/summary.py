"""Paired summary of ixrun.sh. usage: python summary.py <dir>
Ratios are medians of per-round ratios; (a/b) counts rounds the first variant won."""
import glob, re, statistics as st, sys, csv
d = sys.argv[1]; T = {}
def put(bench, metric, v, r, x): T.setdefault((bench, metric), {}).setdefault(v, {})[r] = x
for f in glob.glob(d + "/*.csv"):
    k, v, r = re.search(r"(e2e|prof|snap)-(\w+)-(\d+)\.csv$", f).groups(); r = int(r)
    if k == "snap":
        rows = csv.DictReader(l for l in open(f) if not l.startswith("#"))
        for x in rows:
            for m in ("reads_per_s", "read_p50_us", "read_p99_us", "commit_p50_us", "commit_p99_us", "gate_wait_p99_us", "gate_wait_max_us"):
                put("snap", f"{x['mix']}-{x['workers']} {m}", v, r, float(x[m]))
        continue
    for l in open(f):
        p = l.strip().split(",")
        if k == "e2e" and len(p) == 7 and "prepared" in p[1]:
            put(k, p[0] + " mean_ns", v, r, float(p[4])); put(k, p[0] + " p99_ns", v, r, float(p[6]))
        if k == "prof" and len(p) == 6 and p[4] in ("wall_us_row", "stmt_us_row", "commit_us_row", "alloc_bytes_row", "history_capture", "staging", "publication_write", "wal_sync", "journal", "service") and p[3] in ("scalar", "sample_us"):
            put(k, p[0] + " " + p[4], v, r, float(p[5]))
def ratio(t, a, b, up):
    if a not in t or b not in t: return "-"
    q = [t[a][r] / t[b][r] for r in sorted(set(t[a]) & set(t[b])) if t[b][r]]
    return f"{st.median(q):.3f} ({sum((x > 1) if up else (x < 1) for x in q)}/{len(q)})" if q else "-"
for (b, m), t in sorted(T.items()):
    up = "per_s" in m
    print(f"{b:4} {m:42} " + "  ".join(f"{v} {st.median(t[v].values()):.4g}" for v in ("base", "same", "defer", "sql") if v in t)
          + f"  | defer/base {ratio(t,'defer','base',up)} same/base {ratio(t,'same','base',up)}" + (f" defer/sql {ratio(t,'defer','sql',up)} base/sql {ratio(t,'base','sql',up)}" if "sql" in t else ""))
