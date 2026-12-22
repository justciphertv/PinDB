# usage: rdsum.py <dir>; medians over rounds, PinDB / SQLite paired ratios and rounds won.
import csv,glob,re,sys,collections,statistics as st
d=collections.defaultdict(dict)
for f in glob.glob(sys.argv[1]+'/*.csv'):
    rows,mib,e,r=re.search(r'(\d+)-(\d+)-(\w+)-(\d+)\.csv$',f).groups()
    for x in csv.DictReader(l for l in open(f) if not l.startswith('#')):
        if x['workload'].startswith(('update','insert')): continue
        d[int(rows),int(mib),x['workload'],x['path']][int(r)]=(float(x['ns_per_op']),float(x['p99_ns']))
for k in sorted(d):
    if k[3]=='sqlite_prepared': continue
    a=d[k]; b=d.get(k[:3]+('sqlite_prepared',),{}); R=sorted(set(a)&set(b))
    if not R: continue
    q=[a[r][0]/b[r][0] for r in R]
    print('%8d %3d %-19s %-15s %8.2f %8.2f  %.2f (%d/%d) p99 %.2f'%(*k,st.median(a[r][0] for r in R)/1e3,st.median(b[r][0] for r in R)/1e3,st.median(q),sum(x<1 for x in q),len(q),st.median(a[r][1]/b[r][1] for r in R)))
