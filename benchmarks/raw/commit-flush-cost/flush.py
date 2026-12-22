# Flush cost of one 44,787-byte WAL append plus one 8 KiB journal slot, per commit.
import os,time,statistics as S
d=os.path.expanduser('~/ct/scratch/'); N=300; W=44787; rec=os.urandom(W); slot=os.urandom(8192)
def run(grow,wsync,jsync):
    w=os.open(d+'w',os.O_RDWR|os.O_CREAT|os.O_TRUNC); j=os.open(d+'j',os.O_RDWR|os.O_CREAT|os.O_TRUNC)
    os.pwrite(j,bytes(24576),0)
    if not grow:
        for i in range(N+1): os.pwrite(w,bytes(W),i*W)
    os.fsync(w); os.fsync(j); a=[];b=[]
    for i in range(N):
        t=time.perf_counter(); os.pwrite(w,rec,i*W); wsync(w); u=time.perf_counter()
        os.pwrite(j,slot,8192*(1+i%2)); jsync(j); a.append(u-t); b.append(time.perf_counter()-u)
    os.close(w);os.close(j);os.unlink(d+'w');os.unlink(d+'j')
    return S.median(a)*1e6,S.median(b)*1e6,(sum(a)+sum(b))/N*1e6
V={'grow_fsync':(1,os.fsync,os.fsync),'grow_fsync_again':(1,os.fsync,os.fsync),'grow_jdata':(1,os.fsync,os.fdatasync),'grow_data':(1,os.fdatasync,os.fdatasync),'overwrite_fsync':(0,os.fsync,os.fsync),'overwrite_data':(0,os.fdatasync,os.fdatasync)}
K=list(V); out={k:[] for k in K}
print('round,variant,wal_p50_us,journal_p50_us,mean_total_us')
for r in range(12):
    for k in K[r%6:]+K[:r%6]:
        x=run(*V[k]); out[k].append(x); print(f'{r+1},{k},'+','.join(f'{v:.1f}' for v in x))
b=out['grow_fsync']
for k in K: print('#',k,*(f'{S.median(x[i] for x in out[k]):.0f}' for i in range(3)),f'mean ratio {S.median(x[2]/y[2] for x,y in zip(out[k],b)):.3f} wins {sum(x[2]<y[2] for x,y in zip(out[k],b))}/12')
