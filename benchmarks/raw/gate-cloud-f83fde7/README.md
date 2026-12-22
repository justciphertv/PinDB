# First full release-gate run (provisional, cloud VM)

`benchmarks/gate/run.sh <dir> 4` at `f83fde7`, from a clean tree, on a 4-CPU cloud VM (ext4 on a
virtio disk, 81% free) on Dec 22, 2026. The scoreboard is [scoreboard.md](scoreboard.md); the
machine record is [env.txt](env.txt); every CSV and log is here, one per engine, harness and
round. `build.log` and the binaries are left out.

**Everything here is provisional.** The SQLite side is the system library, 3.45.1, not the
target 3.55.0 (the amalgamation could not be downloaded on this machine). A virtual disk cannot
qualify flush behavior, and the VM has only 4 CPUs, so the 8- and 16-thread cells oversubscribe
it. No status in docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md changes because of this run.

What it adds that earlier runs did not have:

- **Concurrent durable transactions:** PinDB committed 2.36x SQLite's rate at 8 writers and
  3.20x at 16 (4/4 rounds each), with SQLite serializing its writers. At 4 writers the interval
  includes 1. The competitive target is 5–10x.
- **Concurrent readers:** PinDB stayed near 540,000 reads/s from 4 to 16 threads while SQLite rose
  to 767,000/s, so PinDB was 0.77x at 8 and 0.71x at 16. Whether that is contention in PinDB's
  read path or an effect of oversubscribing 4 CPUs needs a run on more cores.
- **Mixed workloads:** PinDB's writes were ahead (1.07x to 1.53x), its reads behind (0.81x to 0.85x).
- **Startup:** a clean open of the 100k fixture took 18.8 ms against SQLite's 0.09 ms, and the first
  read 79 µs against 7 µs.
- **Memory:** PinDB's highest peak RSS over the concurrency cells was 49.5 MiB against 34.4 MiB.

The single-thread rows agree in kind with the earlier Linux studies: SQLite wins every write
row and most reads, PinDB wins 1,024-row covering scans and streamed range reads, and PinDB's
WAL bytes per commit are lower.
