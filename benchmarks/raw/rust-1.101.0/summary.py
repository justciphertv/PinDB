# usage: each.py <dir>; 1.101.0 against each 1.98.1 copy, and the geometric mean over workloads per round
import csv,glob,os,random,re,statistics as st,sys
from math import log,exp
D={}
for p in glob.glob(sys.argv[1]+'/*-*-*.csv'):
    m=re.fullmatch(r'(old|sam|new)-(idx|join)-(\d+)\.csv',os.path.basename(p))
    for x in csv.DictReader([l for l in open(p) if l.strip() and l[0]!='#']):
        D.setdefault((m[2],x['workload'],x.get('path','')),{})[m[1],int(m[3])]=float(x.get('us_per_op') or x['ns_per_op'])
random.seed(1)
def ci(v):
    b=sorted(st.median(random.choices(v,k=len(v))) for _ in range(4000)); return f'{st.median(v):.3f} [{b[100]:.3f} {b[3899]:.3f}]'
R=range(1,19)
for k,e in sorted(D.items()): print(f"{' '.join(k):44} new/old {ci([e['new',r]/e['old',r] for r in R])}  new/sam {ci([e['new',r]/e['sam',r] for r in R])}")
for a,b in (('new','old'),('new','sam'),('sam','old')):
    v=[exp(st.mean(log(e[a,r]/e[b,r]) for e in D.values())) for r in R]; print('ALL',a+'/'+b,ci(v),sum(q<1 for q in v),'/18')
