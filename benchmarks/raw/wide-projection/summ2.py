# Median per cell over the 8 focused rounds (g*), ae357b2 vs 4b3; geomean across tables.
import csv,glob,statistics as st,math,collections,sys
pre=sys.argv[1] if len(sys.argv)>1 else 'g'; new=sys.argv[2] if len(sys.argv)>2 else '4b3'
d={}
for p in glob.glob(pre+'[0-9]*-*.csv'):
    b=p.split('-',1)[1][:-4]
    for r in csv.DictReader(open(p)):
        if r['ns_per_row']=='limit': continue
        d.setdefault((r['table'],int(r['width']),r['path'],int(r['rows'])),{}).setdefault(b,[]).append(r)
g=collections.defaultdict(list);al=collections.defaultdict(list);pk=collections.defaultdict(list)
for k,v in d.items():
    if 'ae357b2' in v and new in v:
        m=lambda b,f: st.median(float(x[f]) for x in v[b])
        g[k[1:]].append(m(new,'ns_per_row')/m('ae357b2','ns_per_row'))
        al[k[1:]].append((m('ae357b2','allocs'),m(new,'allocs')))
        pk[k[1:]].append((m('ae357b2','peak_bytes'),m(new,'peak_bytes')))
print("width,path,rows,time_delta_pct,per_table_pct,allocs_base,allocs_new,peak_base,peak_new")
for k in sorted(g):
    gm=math.exp(sum(map(math.log,g[k]))/len(g[k]))
    a=al[k];p=pk[k]
    print(f"{k[0]},{k[1]},{k[2]},{(gm-1)*100:+.1f},{' '.join(f'{(x-1)*100:+.0f}' for x in g[k])},{sum(x for x,_ in a)/len(a):.1f},{sum(y for _,y in a)/len(a):.1f},{sum(x for x,_ in p)/len(p):.0f},{sum(y for _,y in p)/len(p):.0f}")
