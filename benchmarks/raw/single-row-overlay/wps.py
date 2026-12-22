import csv,sys,statistics as st
d,cs,n=sys.argv[1],sys.argv[2].split(','),int(sys.argv[3]); R=range(1,n+1)
E={(c,r):{(x[0],x[4]):float(x[5]) for x in csv.reader(open(f'{d}/raw-{c}-{r}.csv')) if len(x)==6 and x[3]=='scalar'} for c in cs for r in R}
for w in('sql_prepared_plain','sql_prepared_plain_scattered','sql_prepared_indexed','sql_unprepared_indexed','native_plain','native_indexed','native_indexed_batch','update_indexed'):
  for k in('wall_us_row','stmt_us_row','commit_us_row'):
    if (w,k) not in E[cs[0],1]: continue
    b=[E[cs[0],r][w,k] for r in R]; o=f'{w:29}{k:14}{st.median(b):9.3f}'
    for c in cs[1:]:
        v=[E[c,r][w,k] for r in R]; o+=f' | {c} {st.median(v):9.3f} x{st.median(y/x for x,y in zip(b,v)):.3f} ({sum(y<x for x,y in zip(b,v))}/{n})'
    print(o)
