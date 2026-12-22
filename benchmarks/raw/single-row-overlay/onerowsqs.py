import csv,statistics as st
R=range(1,7);d='onerow-lx/sql/'
def rd(c,r):
    o={}
    for x in csv.DictReader(l for l in open(f'{d}e2e-{c}-{r}.csv') if l[0]!='#'): o.setdefault((x['workload'],x['path']),[]).append(float(x['ns_per_op']))
    return {k:st.median(v) for k,v in o.items()}
E={(c,r):rd(c,r) for c in('base','cand','sql') for r in R}
print(sorted({k[1] for k in E['sql',1]}))
for w in sorted({k[0] for k in E['base',1]}):
    sp=[k for k in E['sql',1] if k[0]==w]
    if not sp: print(w,'no sqlite row');continue
    g=lambda c,k:[E[c,r][k] for r in R]; b,l,q=g('base',(w,'pindb_prepared')),g('cand',(w,'pindb_prepared')),g('sql',sp[0])
    print(f"{w:20} base {st.median(b)/1e3:9.3f} cand {st.median(l)/1e3:9.3f} sqlite {st.median(q)/1e3:9.3f}  cand/base {st.median(y/x for x,y in zip(b,l)):.3f} ({sum(y<x for x,y in zip(b,l))}/6)  cand beats sqlite {sum(y<x for x,y in zip(q,l))}/6")
