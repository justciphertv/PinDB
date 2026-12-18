"""Phase 13.6C: median over 5 rounds of the per-run medians, per (workload, build)."""
import glob, os, statistics, sys
E = sys.argv[1]
data, meta = {}, {}
for path in sorted(glob.glob(E + "/r*-*.csv")):
    if path.endswith(".trials.csv"):
        continue
    build = os.path.basename(path).split("-", 1)[1][:-4]
    for line in open(path):
        if line.startswith("# wal_bytes_per_commit") or line.startswith("# footprint") or line.startswith("# commit_us_median") or line.startswith("# wal_frames"):
            for item in line[2:].split():
                if "=" in item:
                    meta.setdefault((build, item.split("=")[0]), []).append(float(item.split("=")[1]))
            continue
        if line.startswith("#") or line.startswith("workload"):
            continue
        parts = line.strip().split(",")
        if len(parts) >= 5:
            data.setdefault((parts[0], parts[1].replace("sqlite_prepared", "pindb_prepared")), {}).setdefault(build, []).append(float(parts[4]))
print("workload,path,v1_us,v2_us,sqlite_us,v2_vs_v1_pct,v1_vs_sqlite_x,n")
for key in sorted(data):
    v = data[key]
    med = lambda b: statistics.median(v[b]) / 1000 if b in v else float("nan")
    a, b, c = med("v1"), med("v2"), med("sq")
    print(f"{key[0]},{key[1]},{a:.2f},{b:.2f},{c:.2f},{100*(b-a)/a:+.1f},{a/c:.2f},{len(v.get('v1',[]))}/{len(v.get('v2',[]))}/{len(v.get('sq',[]))}")
for key in sorted(meta):
    print(f"# {key[0]} {key[1]} median={statistics.median(meta[key]):.0f} values={[int(x) for x in meta[key]]}")
