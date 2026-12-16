# Paired analysis of single-row TEXT trials: per round, compare each build with 1977d6c.
import csv, glob, os, re, statistics as st, sys, math
d = sys.argv[1]
def val(path, field, path_filter=None):
    with open(path, encoding="utf-8") as f:
        rows = [r for r in csv.DictReader(l for l in f if not l.startswith("#"))]
    for r in rows:
        if path_filter is None or r.get("path") == path_filter:
            return float(r[field])
T = {14: 2.145, 9: 2.262, 19: 2.093}
out = csv.writer(sys.stdout, lineterminator="\n")
out.writerow(["metric","build","n","median_base","median_build","mean_diff_%","ci95_low_%","ci95_high_%","build_slower_rounds"])
for metric, prefix, field, pf in [("counted_exec_ns","res","exec_ns","owned"),("counted_allocs","res","allocs","owned"),("uncounted_p50_ns","wrk","p50_ns",None),("uncounted_p99_ns","wrk","p99_ns",None),("uncounted_ops_per_s","wrk","ops_per_s",None)]:
    rounds = sorted({int(re.search(r"-(\d+)-", os.path.basename(p)).group(1)) for p in glob.glob(os.path.join(d, f"{prefix}-*-1977d6c.csv"))})
    for b in ["ae8674c", "cache"]:
        base, other, diffs = [], [], []
        for r in rounds:
            x = val(os.path.join(d, f"{prefix}-{r}-1977d6c.csv"), field, pf)
            y = val(os.path.join(d, f"{prefix}-{r}-{b}.csv"), field, pf)
            base.append(x); other.append(y); diffs.append((y / x - 1) * 100)
        n = len(diffs); m = st.mean(diffs); sd = st.stdev(diffs) if n > 1 else 0
        t = T.get(n - 1, 2.0); h = t * sd / math.sqrt(n)
        slower = sum(1 for x, y in zip(base, other) if (y > x) != (metric == "uncounted_ops_per_s") and y != x)
        out.writerow([metric, b, n, f"{st.median(base):.1f}", f"{st.median(other):.1f}", f"{m:+.2f}", f"{m-h:+.2f}", f"{m+h:+.2f}", f"{slower}/{n}"])
