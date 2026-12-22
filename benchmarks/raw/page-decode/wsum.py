# usage: wsum.py <dir>; prepared path: medians, four-way/direct and engine/SQLite paired ratios, misses per op.
import csv,glob,re,sys,collections,statistics as st
d=collections.defaultdict(dict); m=collections.defaultdict(list)
for f in glob.glob(sys.argv[1]+'/*.csv'):
    rows,mib,e,r=re.search(r'(\d+)-(\d+)-(\w+)-(\d+)\.csv$',f).groups(); ops={}
    for x in csv.DictReader(l for l in open(f) if not l.startswith('#')):
        if x['path'] in('pindb_prepared','sqlite_prepared') and not x['workload'].startswith(('update','insert')):
            d[int(rows),int(mib),x['workload']][e,int(r)]=(float(x['ns_per_op'])/1e3,float(x['p99_ns'])); ops[x['workload']]=int(x['ops'])
    for l in open(f[:-3]+'log'):
        p=l.strip().split(',')
        if p[0]=='pool' and p[2]!='0': m[int(rows),int(mib),p[1],e].append(int(p[4])/ops[p[1]])
print('rows mib workload direct four sql | four/direct won p99 | direct/sql four/sql won | miss/op direct four')
for k in sorted(d):
    a=d[k]; R=sorted({r for _,r in a if all((e,r) in a for e in('pin','pin4','sql'))})
    if not R: continue
    q=lambda x,y,i=0:[a[x,r][i]/a[y,r][i] for r in R]; M=lambda e:st.median(a[e,r][0] for r in R)
    w=lambda v:'%d/%d'%(sum(x<1 for x in v),len(v)); f=q('pin4','pin'); s=q('pin4','sql')
    print('%7d %2d %-18s %7.2f %7.2f %7.2f | %.3f %s %.2f | %.2f %.2f %s | %.3f %.3f'%(*k,M('pin'),M('pin4'),M('sql'),st.median(f),w(f),st.median(q('pin4','pin',1)),st.median(q('pin','sql')),st.median(s),w(s),st.median(m[(*k,'pin')]),st.median(m[(*k,'pin4')])))
