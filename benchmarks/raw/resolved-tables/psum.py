import csv,glob,os,re,sys,statistics as st
d=sys.argv[1]
def pair(name,get,rounds):
    b=[];m=[]
    for r in rounds:
        x,y=get('base',r),get('memo',r)
        if not x or y is None: return
        b.append(x);m.append(y)
    print(f"{name:42} {st.median(b):9.3f} -> {st.median(m):9.3f}  ratio {st.median(y/x for x,y in zip(b,m)):.3f}  wins {sum(y<x for x,y in zip(b,m))}/{len(b)}")
def rd(p): return list(csv.reader(l for l in open(p) if not l.startswith('#')))
R=sorted({int(re.search(r'-(\d+)\.csv',f).group(1)) for f in glob.glob(d+'/prof-base-*.csv')})
P={(c,r):{(x[0],x[4]):float(x[5]) for x in rd(f'{d}/prof-{c}-{r}.csv') if len(x)==6 and x[3] in('scalar','phase_us')} for c in('base','memo') for r in R}
if P: 
  for w in('sql_prepared_plain','sql_prepared_indexed','native_indexed','sql_unprepared_indexed','update_indexed'):
      for k in('wall_us_row','stmt_us_row','commit_us_row','allocs_row'):
          pair(f'prof {w} {k}',lambda c,r:P[c,r].get((w,k)),R)
R=sorted({int(re.search(r'-(\d+)\.csv',f).group(1)) for f in glob.glob(d+'/e2e-base-*.csv')})
rows={(c,r):rd(f'{d}/e2e-{c}-{r}.csv') for c in('base','memo') for r in R}
h=rows['base',R[0]][0]; print(h, rows['base',R[0]][1])
E={k:[dict(zip(h,x)) for x in v[1:]] for k,v in rows.items()}
num=[c for c in h if c in('ns_per_op','p99_ns')]
for w in sorted({x[h[0]] for x in map(lambda q:q,E['base',R[0]])}):
  for e in sorted({x[h[1]] for x in E['base',R[0]]}):
    for n in num:
        def g(c,r):
            v=[float(x[n]) for x in E[c,r] if x[h[0]]==w and x[h[1]]==e]
            return st.median(v) if v else None
        pair(f'{w} {e} {n}',g,R)
