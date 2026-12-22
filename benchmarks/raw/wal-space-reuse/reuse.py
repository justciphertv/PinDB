# One commit = a 44,787-byte WAL append + flush, then an 8 KiB journal slot + flush.
# Compares ways of having WAL space ready. Preparation done during commits is timed.
# usage: reuse.py <scratch dir> <rounds> <commits>
import os,sys,time,statistics as S
d,R,N=sys.argv[1],int(sys.argv[2]),int(sys.argv[3])
W=44787; rec=os.urandom(W); slot=os.urandom(8192); M=1<<20
B=getattr(os,'O_BINARY',0); zero=bytes(M)
def put(f,data,at):
    os.lseek(f,at,0); assert os.write(f,data)==len(data)
def run(kind):
    fl=os.O_RDWR|os.O_CREAT|os.O_TRUNC|B
    w=os.open(os.path.join(d,'w'),fl); j=os.open(os.path.join(d,'j'),fl)
    put(j,bytes(24576),0); total=(N+1)*W; ready=0
    if kind=='recycled':
        old=os.urandom(M)
        for i in range(total//M+1): put(w,old,i*M)
    elif kind=='zeroed':
        for i in range(total//M+1): put(w,zero,i*M)
    elif kind=='fallocate': os.posix_fallocate(w,0,total)
    elif kind=='setlen': os.ftruncate(w,total)
    chunk={'chunk1':1,'chunk4':4}.get(kind,0)*M
    os.fsync(w); os.fsync(j); a=[];b=[]; t0=time.perf_counter()
    for i in range(N):
        t=time.perf_counter()
        if chunk and (i+1)*W>ready:
            for k in range(chunk//M): put(w,zero,ready+k*M)
            ready+=chunk
        put(w,rec,i*W); os.fsync(w); u=time.perf_counter()
        put(j,slot,8192*(1+i%2)); os.fsync(j); v=time.perf_counter()
        a.append(u-t); b.append(v-t)
    mean=(time.perf_counter()-t0)/N*1e6
    os.close(w);os.close(j);os.unlink(os.path.join(d,'w'));os.unlink(os.path.join(d,'j'))
    b.sort(); return S.median(a)*1e6,S.median(b)*1e6,mean,b[int(N*.99)]*1e6
K=['grow','grow_again','recycled','zeroed','chunk1','chunk4','setlen']+(['fallocate'] if hasattr(os,'posix_fallocate') else [])
out={k:[] for k in K}; print('round,variant,wal_p50_us,total_p50_us,total_mean_us,total_p99_us')
for r in range(R):
    s=r%len(K)
    for k in K[s:]+K[:s]:
        x=run(k); out[k].append(x); print(f'{r+1},{k},'+','.join(f'{v:.1f}' for v in x),flush=True)
for k in K:
    q=[x[2]/y[2] for x,y in zip(out[k],out['grow'])]
    print('#',k,*(f'{S.median(x[i] for x in out[k]):.0f}' for i in range(4)),f'mean ratio {S.median(q):.3f} wins {sum(v<1 for v in q)}/{R}')
