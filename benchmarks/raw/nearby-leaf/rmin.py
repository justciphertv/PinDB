import csv,sys,statistics as st
d,cs,n=sys.argv[1],sys.argv[2].split(','),int(sys.argv[3]); R=range(1,n+1)
E={(c,r):{(x['workload'],x['path']):float(x['ns_per_op']) for x in csv.DictReader(l for l in open(f'{d}/e2e-{c}-{r}.csv') if l[0]!='#')} for c in cs for r in R}
for k in sorted(E[cs[0],1]):
    b=[E[cs[0],r][k] for r in R]; o=f'{k[0]:19}{k[1]:16} med {st.median(b):10.0f} min {min(b):10.0f}'
    for c in cs[1:]:
        v=[E[c,r][k] for r in R]; o+=f' | {c} med {st.median(y/x for x,y in zip(b,v)):.3f} min {min(v)/min(b):.3f} ({sum(y<x for x,y in zip(b,v))})'
    print(o)
