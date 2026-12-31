# One-flush commit with pages held until the journal names them (finding 43), cloud VM, provisional

Measured on Dec 30, 2026, about 9:30 PM US Central, on a 4-CPU cloud VM with a virtual disk: every number here
is provisional. `old` is `6de63ca`, `new` is the fix (ADR 0028, "Pages wait for the journal"). `idxbench` at 100k
rows, 6 alternating rounds, `--ops 300 --trials 3 --update-ops 300 --insert-batches 20 --cache-mib 16
--key-format 2 --row-format 3 --wal 2 --commit-flushes 1`. Medians of the `pindb_prepared` rows, ns per operation:

| Workload | old | new | new / old | Rounds new was faster |
|---|---:|---:|---:|---:|
| pk_point | 4872 | 4618 | 0.95 | 4/6 |
| unique_point | 6005 | 5958 | 0.99 | 4/6 |
| prefix_eq16 | 6629 | 6826 | 1.03 | 1/6 |
| range32 | 9245 | 9406 | 1.02 | 2/6 |
| update_indexed | 231051 | 237487 | 1.03 | 3/6 |
| insert_indexed | 6289 | 6489 | 1.03 | 2/6 |
| insert_plain | 1932 | 1920 | 0.99 | 3/6 |

Level within this VM's noise. Durable updates ran slower in both builds than on Dec 28 (166 us), which is the
machine, not the change.
