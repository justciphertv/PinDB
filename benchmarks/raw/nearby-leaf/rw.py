import csv,sys,statistics as st
d=sys.argv[1]; cs=sys.argv[2].split(','); R=range(1,int(sys.argv[3])+1)
def rd(c,r):
    q=list(csv.DictReader(l for l in open(f'{d}/e2e-{c}-{r}.csv') if l[0]!='#')); return q
E={(c,r):rd(c,r) for c in cs for r in R}
keys=sorted({(x['workload'],x['path']) for x in E[cs[0],1]})
for w,p in keys:
    if ('insert' in w or 'update' in w)!=('wr' in d): continue
    for n in('ns_per_op','p99_ns'):
        g=lambda c,r: st.median(float(x[n]) for x in E[c,r] if (x['workload'],x['path'])==(w,p))
        b=[g(cs[0],r) for r in R]; o=f'{w:19}{p:16}{n:10}{st.median(b):11.1f}'
        for c in cs[1:]:
            v=[g(c,r) for r in R]; o+=f' | {c} {st.median(y/x for x,y in zip(b,v)):.3f} ({sum(y<x for x,y in zip(b,v))})'
        print(o)
