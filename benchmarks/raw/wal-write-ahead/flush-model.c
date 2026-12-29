#define _GNU_SOURCE
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
static double now(){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec*1e6+t.tv_nsec/1e3;}
static void fill(int fd, off_t n){char z[65536];memset(z,0,sizeof z);for(off_t o=0;o<n;o+=65536)pwrite(fd,z,65536,o);fsync(fd);}
int main(int c,char**v){char buf[65536];memset(buf,7,sizeof buf);int N=300;char p[3][256];
for(int i=0;i<3;i++)snprintf(p[i],256,"%s.%d",v[1],i);
for(int round=0;round<2;round++) for(int mode=0;mode<4;mode++){
 int w=open(p[0],O_RDWR|O_CREAT|O_TRUNC,0644), j=open(p[1],O_RDWR|O_CREAT|O_TRUNC,0644), t=open(p[2],O_RDWR|O_CREAT|O_TRUNC,0644);
 fill(j,24576); fill(t,32<<20); if(mode&1) fill(w,32<<20);
 off_t woff=0, tend=32<<20; double tw=0,tj=0,s;
 for(int i=0;i<N;i++){
   pwrite(w,buf,24576,woff); woff+=24576;
   s=now(); fsync(w); tw+=now()-s;
   pwrite(j,buf,8192,8192*(1+i%2)); s=now(); fsync(j); tj+=now()-s;
   for(int k=0;k<5;k++){ if(mode&2){pwrite(t,buf,8192,tend); tend+=8192;} else pwrite(t,buf,8192,(off_t)((i*37+k*101)%4000)*8192); }
 }
 printf("wal %s, tree %s: wal fsync %.0f us, journal fsync %.0f us\n", (mode&1)?"overwrite":"append", (mode&2)?"append":"overwrite", tw/N, tj/N);
 close(w);close(j);close(t);
}
for(int i=0;i<3;i++)unlink(p[i]);return 0;}
