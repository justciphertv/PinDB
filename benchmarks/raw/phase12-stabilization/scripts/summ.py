# Summarize results (r{1..3}-{cfg}.csv) and workers (w*-{cfg}.csv) runs.
import csv, sys, glob, os, statistics as st
d = sys.argv[1]; kind = sys.argv[2]  # results|workers|million
cfgs = ["orig", "contig", "cache", "off"]
def load(pattern):
    rows = {}
    for f in sorted(glob.glob(os.path.join(d, pattern))):
        with open(f, encoding="utf-8") as fh:
            lines = [l for l in fh if not l.startswith("#")]
        for r in csv.DictReader(lines):
            yield f, r
out = csv.writer(sys.stdout, lineterminator="\n")
if kind == "results":
    data = {}
    for c in cfgs:
        for f, r in load(f"r*-{c}.csv"):
            if r["path"] != "owned": continue
            k = (r["table"], int(r["rows"]))
            data.setdefault(k, {}).setdefault(c, []).append(r)
    out.writerow(["table","rows"] + [f"exec_{c}" for c in cfgs] + ["contig_vs_orig_%","cache_vs_orig_%","cache_vs_contig_%","off_vs_contig_%","allocs_orig","allocs_cache","alloc_bytes_orig","alloc_bytes_cache","peak_orig","peak_cache","drop_orig","drop_cache","retained_cache"])
    for k in sorted(data, key=lambda k: (k[0], k[1])):
        v = data[k]
        med = {c: st.median(float(r["exec_ns"]) for r in v[c]) for c in cfgs if c in v}
        pct = lambda a, b: f"{(med[a]/med[b]-1)*100:+.1f}" if a in med and b in med else ""
        g = lambda c, f: v[c][0][f] if c in v else ""
        dm = lambda c: f'{st.median(float(r["drop_ns"]) for r in v[c]):.0f}' if c in v else ""
        out.writerow([k[0], k[1]] + [f"{med.get(c,0):.0f}" for c in cfgs] + [pct("contig","orig"), pct("cache","orig"), pct("cache","contig"), pct("off","contig"), g("orig","allocs"), g("cache","allocs"), g("orig","alloc_bytes"), g("cache","alloc_bytes"), g("orig","peak_bytes"), g("cache","peak_bytes"), dm("orig"), dm("cache"), max(int(r["retained_bytes"]) for r in v.get("cache", [{"retained_bytes":0}]))])
else:
    pat = "w*-{}.csv" if kind == "workers" else "m-{}.csv"
    data = {}
    for c in cfgs:
        for f, r in load(pat.format(c)):
            k = (r["table"], int(r["rows"]), int(r["workers"]))
            data.setdefault(k, {}).setdefault(c, []).append(r)
    out.writerow(["table","rows","workers"] + [f"ops_s_{c}" for c in cfgs] + ["cache_vs_orig_%","cache_vs_contig_%","contig_vs_orig_%","off_vs_contig_%"] + [f"p99_{c}" for c in cfgs] + ["cpu_orig","cpu_cache","minflt_orig","minflt_contig","minflt_cache","rss_orig_kib","rss_contig_kib","rss_cache_kib","retained_max_cache"])
    for k in sorted(data):
        v = data[k]
        ops = {c: st.median(float(r["ops_per_s"]) for r in v[c]) for c in cfgs if c in v}
        pct = lambda a, b: f"{(ops[a]/ops[b]-1)*100:+.1f}" if a in ops and b in ops and ops[b] else ""
        m = lambda c, f: (f"{st.median(float(r[f]) for r in v[c] if r[f] != ''):.0f}" if c in v and any(r[f] != '' for r in v[c]) else "")
        mf = lambda c, f: (f"{st.median(float(r[f]) for r in v[c] if r[f] != ''):.2f}" if c in v and any(r[f] != '' for r in v[c]) else "")
        out.writerow(list(k) + [f"{ops.get(c,0):.0f}" for c in cfgs] + [pct("cache","orig"), pct("cache","contig"), pct("contig","orig"), pct("off","contig")] + [m(c,"p99_ns") for c in cfgs] + [m("orig","cpu_ns_per_op"), m("cache","cpu_ns_per_op"), mf("orig","minflt_per_op"), mf("contig","minflt_per_op"), mf("cache","minflt_per_op"), m("orig","peak_rss_kib"), m("contig","peak_rss_kib"), m("cache","peak_rss_kib"), max((int(r["retained_max"]) for r in v.get("cache", [])), default=0)])
