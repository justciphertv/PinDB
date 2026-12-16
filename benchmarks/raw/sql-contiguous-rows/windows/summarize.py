import csv,statistics as st,sys
pre=sys.argv[1] if len(sys.argv)>1 else 'nvme'
AFTER=sys.argv[2] if len(sys.argv)>2 else 'after'
d={}
for r in (1,2,3):
  for b in ('before',AFTER):
    try: f=open(f'{pre}{r}-{b}.csv')
    except FileNotFoundError: continue
    for row in csv.DictReader(f):
      k=(row['table'],row['path'],int(row['rows']))
      d.setdefault(k,{}).setdefault(b,[]).append(row)
def med(rows,f): return st.median(float(x[f]) for x in rows)
def tot(rows): return st.median(float(x['exec_ns'])+float(x['iter_ns'])+float(x['drop_ns']) for x in rows)
print("table,path,rows,exec_before,exec_after,exec_pct,total_before,total_after,total_pct,iter_before,iter_after,drop_before,drop_after,allocs_before,allocs_after,bytes_before,bytes_after,peak_before,peak_after,first_before,first_after")
for k in sorted(d):
  b,a=d[k]['before'],d[k][AFTER]
  eb,ea=med(b,'exec_ns'),med(a,'exec_ns'); tb,ta=tot(b),tot(a)
  print(f"{k[0]},{k[1]},{k[2]},{eb:.0f},{ea:.0f},{(ea/eb-1)*100:.1f},{tb:.0f},{ta:.0f},{(ta/tb-1)*100:.1f},{med(b,'iter_ns'):.0f},{med(a,'iter_ns'):.0f},{med(b,'drop_ns'):.0f},{med(a,'drop_ns'):.0f},{med(b,'allocs'):.2f},{med(a,'allocs'):.2f},{med(b,'alloc_bytes'):.0f},{med(a,'alloc_bytes'):.0f},{med(b,'peak_bytes'):.0f},{med(a,'peak_bytes'):.0f},{med(b,'first_row_ns'):.0f},{med(a,'first_row_ns'):.0f}")
