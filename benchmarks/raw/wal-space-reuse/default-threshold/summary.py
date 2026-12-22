"""Paired summary of r64.sh. usage: python summary.py <dir> <w1|w2>
Each run has 4 consecutive trials per workload. first = trial 1, late = mean of trials 3 and 4, all = mean of 4.
Ratios are medians over rounds of per-round ratios; (a/b) counts rounds where the first variant was faster."""
import glob, re, statistics as st, sys

d, pre = sys.argv[1:3]
runs, ckpt = {}, {}
for f in glob.glob(f"{d}/{pre}-*.log"):
    v, r = re.search(r"-([a-z]+)-(\d+)\.log$", f).groups()
    for l in open(f):
        p = l.strip().split(",")
        if p[0] == "trial" and re.match("update|insert", p[1]):
            runs.setdefault((p[1], v), {}).setdefault(int(r), []).append((int(p[3]), float(p[5]), float(p[7])))
    for l in open(f[:-3] + "csv"):
        m = re.match(r"# wal_bytes_per_commit (\w+)=(\d+) checkpoints=(\d+)", l)
        if m:
            ckpt.setdefault((m[1], v), set()).add((int(m[2]) // 100 * 100, int(m[3])))
part = {"first": [0], "late": [2, 3], "all": [0, 1, 2, 3]}
def val(w, v, r, p, i=1):
    t = {x[0]: x for x in runs[(w, v)][r]}
    return st.mean(t[k][i] for k in part[p])
def ratio(w, a, b, p, i=1):
    rs = sorted(set(runs[(w, a)]) & set(runs[(w, b)]))
    q = [val(w, a, r, p, i) / val(w, b, r, p, i) for r in rs]
    return f"{st.median(q):.3f} ({sum(x < 1 for x in q)}/{len(q)})"
vs = [v for v in ("off", "same", "on", "sql") if any(k[1] == v for k in runs)]
for w in ("update_indexed", "insert_indexed", "insert_plain"):
    print(w, "bytes/commit, checkpoints (off):", sorted(ckpt.get((w, "off"), [])))
    for p in part:
        ns = "  ".join(f"{v} {st.median(val(w, v, r, p) for r in runs[(w, v)]):.0f}/{st.median(val(w, v, r, p, 2) for r in runs[(w, v)]):.0f}" for v in vs)
        c = f"on/off {ratio(w,'on','off',p)}  on/same {ratio(w,'on','same',p)}  same/off {ratio(w,'same','off',p)}  p99 on/off {ratio(w,'on','off',p,2)} same/off {ratio(w,'same','off',p,2)}"
        if "sql" in vs:
            c += f"  on/sql {ratio(w,'on','sql',p)}  off/sql {ratio(w,'off','sql',p)}"
        print(f"  {p:5} mean/p99 ns: {ns}\n        {c}")
