import glob,re,sys,statistics as st
def load(d,pre):
    out={}
    for f in glob.glob(f'{d}/{pre}-*.csv'):
        v,r=re.search(r'-([a-z0-9]+)-(\d+)\.csv$',f).groups()
        for l in open(f):
            p=l.strip().split(',')
            if len(p)==7 and p[0]!='workload' and l[0]!='#':
                out[(v,int(r),p[0],p[1].replace('pindb_','').replace('sqlite_',''))]=[float(x) for x in p[4:7]]
    return out
d,pre,base=sys.argv[1:4]; o=load(d,pre)
vs=sorted({k[0] for k in o})
for w,path in sorted({(k[2],k[3]) for k in o}):
    rs=sorted({k[1] for k in o if k[0]==base and k[2]==w and k[3]==path})
    if not rs: 
        print(w,path,{v:round(st.median(o[k][0] for k in o if k[0]==v and k[2]==w and k[3]==path),1) for v in vs if any(k[0]==v and k[2]==w and k[3]==path for k in o)}); continue
    line=f'{w:20}{path:16}'
    for v in vs:
        c=[r for r in rs if (v,r,w,path) in o]
        if not c: continue
        m=[st.median(o[(v,r,w,path)][i] for r in c) for i in range(3)]
        ra=[o[(v,r,w,path)][0]/o[(base,r,w,path)][0] for r in c]
        line+=f' | {v}: mean {m[0]:.0f} p50 {m[1]:.0f} p99 {m[2]:.0f} x{st.median(ra):.3f} {sum(x<1 for x in ra)}/{len(c)}'
    print(line)
