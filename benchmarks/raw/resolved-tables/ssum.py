import csv,statistics as st
D={}
for c in('sql','base','memo'):
  for r in range(1,7):
    for x in csv.reader(l for l in open(f'sql/{c}-{r}.csv') if l[0]!='#'):
      if len(x)>=5 and x[0]!='workload' and 'ref' not in x[1] and 'borrow' not in x[1]: D.setdefault((x[0],c),{}).setdefault(r,[]).append(float(x[4]))
for w in dict.fromkeys(k[0] for k in D):
  m={c:{r:st.median(v) for r,v in D[w,c].items()} for c in('sql','base','memo') if (w,c) in D}
  print(w,{c:round(st.median(v.values())/1000,3) for c,v in m.items()},'memo<base',sum(m['memo'][r]<m['base'][r] for r in m.get('memo',{})),'memo<sql',sum(m['memo'][r]<m['sql'][r] for r in m['memo']) if 'sql' in m and 'memo' in m else '')
