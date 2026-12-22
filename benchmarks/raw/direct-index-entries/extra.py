"""Readers during writes and the SQLite comparison. usage: python extra.py readers|sqlite <dir>"""
import csv, glob, random, re, statistics as st, sys
random.seed(1); kind, d = sys.argv[1:]
def rows(f): return list(csv.DictReader(l for l in open(f) if l[0] != "#"))
def ci(q, low):
    b = sorted(st.median(random.choices(q, k=len(q))) for _ in range(4000))
    return f"{st.median(q):.3f} ({sum((x < 1) == low and x != 1 for x in q)}/{len(q)}) [{b[100]:.3f} {b[3899]:.3f}]"
T = {}
if kind == "readers":
    for f in glob.glob(d + "/snap-*.csv"):
        v, r = re.search(r"snap-(\w+)-(\d+)\.csv$", f).groups()
        for x in rows(f):
            for m in ("reads_per_s", "read_p99_us", "commits_per_s", "commit_p99_us"): T.setdefault((int(x["workers"]), m), {}).setdefault(r, {})[v] = float(x[m])
    for k, t in sorted(T.items()):
        g = [x for x in t.values() if len(x) == 3]; low = k[1].endswith("us")
        print(*k, "new/pooled-base", ci([2 * x["defer"] / (x["base"] + x["same"]) for x in g], low), " same/base", ci([x["same"] / x["base"] for x in g], low))
else:
    for f in glob.glob(d + "/e2e-*.csv"):
        v, r = re.search(r"e2e-(\w+)-(\d+)\.csv$", f).groups()
        for l in open(f):
            p = l.strip().split(",")
            if len(p) == 7 and "prepared" in p[1] and p[0].startswith(("insert", "update")): T.setdefault(p[0], {}).setdefault(r, {})[v] = float(p[4]) / 1000
    for k, t in sorted(T.items()):
        g = [x for x in t.values() if len(x) == 3]
        print(k, "us", *(f"{v} {st.median(x[v] for x in g):.2f}" for v in ("base", "defer", "sql")), " new/base", ci([x["defer"] / x["base"] for x in g], True), " base/sqlite", f"{st.median(x['base'] / x['sql'] for x in g):.2f}", " new/sqlite", ci([x["defer"] / x["sql"] for x in g], True))
