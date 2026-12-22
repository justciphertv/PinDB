"""Prototype against the mean of the two identical base builds in the same round.
usage: python fgpool.py <dir>... ; ratios are medians, (a/b) counts rounds won, [lo hi] is a 95% bootstrap interval."""
import glob, re, random, statistics as st, sys
random.seed(1); T = {}
for i, d in enumerate(sys.argv[1:]):
    for f in glob.glob(d + "/e2e-*.csv"):
        v, r = re.search(r"e2e-(\w+)-(\d+)\.csv$", f).groups()
        for l in open(f):
            p = l.strip().split(",")
            if len(p) == 7 and "prepared" in p[1] and p[0].startswith(("insert", "update")):
                for m, x in (("mean", p[4]), ("p99", p[6])): T.setdefault((p[0], m), {}).setdefault((i, r), {})[v] = float(x)
def ci(q):
    b = sorted(st.median(random.choices(q, k=len(q))) for _ in range(4000)); return f"{st.median(q):.3f} ({sum(x < 1 for x in q)}/{len(q)}) [{b[100]:.3f} {b[3899]:.3f}]"
for k, t in sorted(T.items()):
    g = [x for x in t.values() if len(x) == 3]
    print(*k, "new/pooled-base", ci([2 * x["defer"] / (x["base"] + x["same"]) for x in g]), " control same/base", ci([x["same"] / x["base"] for x in g]))
