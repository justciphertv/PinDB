import csv,statistics as st,sys
out=[]
print("layout,keys,stage_base_us,stage_new_us,stage_delta_pct,paired_wins_new,commit_base_us,commit_new_us,copies_base,copies_new,moves_new,wal_bytes_base,wal_bytes_new")
for pre in ('arc','arcseq'):
  d={}
  for r in range(1,6):
    for v in ('copycount-base','arc'):
      for row in csv.DictReader(open(f'{pre}-r{r}-{v}.csv')):
        d.setdefault((row['layout'],int(row['keys'])),{}).setdefault(v,{})[r]=row
  for k in sorted(d):
    b,a=d[k]['copycount-base'],d[k]['arc']
    m=lambda x,f: st.median(float(y[f]) for y in x.values())
    wins=sum(float(a[r]['staging_us'])<float(b[r]['staging_us']) for r in b)
    sb,sa=m(b,'staging_us'),m(a,'staging_us')
    print(f"{k[0]},{k[1]},{sb:.0f},{sa:.0f},{(sa/sb-1)*100:+.1f},{wins}/5,{m(b,'commit_us'):.0f},{m(a,'commit_us'):.0f},{m(b,'node_copies'):.1f},{m(a,'node_copies'):.1f},{m(a,'node_moves'):.1f},{m(b,'wal_bytes_per_commit'):.0f},{m(a,'wal_bytes_per_commit'):.0f}")
