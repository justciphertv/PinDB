// LD_PRELOAD shim for profiling only: fsync and fdatasync return at once.
#include <unistd.h>
int fsync(int fd) { (void)fd; return 0; }
int fdatasync(int fd) { (void)fd; return 0; }
