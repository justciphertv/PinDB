# usage: decsum.py <dir>; new decoder and identical copy against base, paired by round.
import csv,glob,re,sys,collections,statistics as st
d=collections.defaultdict(dict)
for f in glob.glob(sys.argv[1]+'/*.csv'):
    rows,mib,e,r=re.search(r'(\d+)-(\d+)-(\w+)-(\d+)\.csv$',f).groups()
    for x in csv.DictReader(l for l in open(f) if not l.startswith('#')):
        if not x['workload'].startswith(('update','insert')): d[int(rows),int(mib),x['workload'],x['path']][e,int(r)]=(float(x['ns_per_op'])/1e3,float(x['p99_ns']))
print('rows mib workload path base new | new/base won p99 | same/base won')
for k in sorted(d):
    a=d[k]; R=sorted({r for _,r in a if all((e,r) in a for e in('ibase','isame','inew'))})
    if not R: continue
    q=lambda x,i=0:[a[x,r][i]/a['ibase',r][i] for r in R]; w=lambda v:'%d/%d'%(sum(x<1 for x in v),len(v))
    print('%7d %2d %-18s %-15s %7.2f %7.2f | %.3f %s %.2f | %.3f %s'%(*k,st.median(a['ibase',r][0] for r in R),st.median(a['inew',r][0] for r in R),st.median(q('inew')),w(q('inew')),st.median(q('inew',1)),st.median(q('isame')),w(q('isame'))))
