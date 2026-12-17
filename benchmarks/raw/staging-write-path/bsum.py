import csv,statistics as st,sys
E='D:/pindb-build/evidence/p137'; a,b=sys.argv[1],sys.argv[2]; pre=sys.argv[3] if len(sys.argv)>3 else 'batch'
d={}
for r in (1,2,3):
  for v in (a,b):
    for row in csv.DictReader(open(f'{E}/{pre}-r{r}-{v}.csv')):
      d.setdefault((row['layout'],int(row['keys'])),{}).setdefault(v,[]).append(row)
print(f'layout,keys,commit_{a},commit_{b},d%,stage_{a},stage_{b},d%,stage_per_key_{b},wal_{a},wal_{b},base_reads,check_reads,skipped,staged_reads,in_place')
order={'sequential':0,'scattered':1,'clustered':2,'mixed':3}
for k in sorted(d,key=lambda k:(order[k[0]],k[1])):
  m=lambda v,f: st.median(float(x[f]) for x in d[k][v])
  ca,cb=m(a,'commit_us'),m(b,'commit_us'); sa,sb=m(a,'staging_us'),m(b,'staging_us'); n=d[k][b][0]
  print(f"{k[0]},{k[1]},{ca:.0f},{cb:.0f},{(cb/ca-1)*100:+.1f},{sa:.0f},{sb:.0f},{(sb/sa-1)*100:+.1f},{sb/k[1]:.2f},{m(a,'wal_bytes_per_commit'):.0f},{m(b,'wal_bytes_per_commit'):.0f},{n['base_reads']},{n['check_reads']},{n['checks_skipped']},{n['staged_reads']},{n['in_place']}")
