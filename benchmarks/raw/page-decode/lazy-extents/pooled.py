# usage: pooled.py <dir>...; new build / mean of the two identical base builds in the same round, 95% bootstrap interval of the median.
import csv,glob,re,sys,collections,random,statistics as st
random.seed(1); d=collections.defaultdict(dict)
for i,g in enumerate(sys.argv[1:]):
    for f in glob.glob(g+'/*.csv'):
        rows,mib,e,r=re.search(r'(\d+)-(\d+)-(\w+)-(\d+)\.csv$',f).groups()
        for x in csv.DictReader(l for l in open(f) if not l.startswith('#')):
            if not x['workload'].startswith(('update','insert')): d[int(rows),int(mib),x['workload'],x['path']][e,i,int(r)]=float(x['ns_per_op'])
def ci(v):
    b=sorted(st.median(random.choices(v,k=len(v))) for _ in range(4000)); return '%.3f [%.3f %.3f] %d/%d'%(st.median(v),b[100],b[3899],sum(x<1 for x in v),len(v))
print('rows mib workload path | new / mean(base,same) | same / base')
for k,a in sorted(d.items()):
    R=[(i,r) for e,i,r in a if e=='xnew' and ('xbase',i,r) in a and ('xsame',i,r) in a]
    if R: print('%7d %2d %-18s %-15s | %s | %s'%(*k,ci([2*a[('xnew',)+q]/(a[('xbase',)+q]+a[('xsame',)+q]) for q in R]),ci([a[('xsame',)+q]/a[('xbase',)+q] for q in R])))
