"""Append S bytes then fsync, 40 times per size, to a WAL-like file on the given directory.
Measures what a smaller per-commit WAL write saves in append+sync time. Python overhead is
included; one process; file removed afterwards."""
import os, statistics, sys, time
d = sys.argv[1]
sizes = [int(s) for s in sys.argv[2].split(",")]
print("bytes,rounds,median_us,p90_us,max_us")
for size in sizes:
    path = os.path.join(d, f"wal-{size}.bin")
    buf = os.urandom(size)
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC | getattr(os, "O_BINARY", 0))
    times = []
    for r in range(45):
        t = time.perf_counter(); os.write(fd, buf); os.fsync(fd); dt = time.perf_counter() - t
        if r >= 5: times.append(dt * 1e6)
    os.close(fd); os.remove(path)
    times.sort()
    print(f"{size},{len(times)},{statistics.median(times):.0f},{times[int(len(times)*0.9)]:.0f},{times[-1]:.0f}")
