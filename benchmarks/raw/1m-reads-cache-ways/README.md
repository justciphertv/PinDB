# Where 1M-row reads lose to SQLite, and the four-way page cache (provisional, cloud VM)

The owner picked "Faster 1M-row reads" (Dec 26, 2026, US Central evening). Build `e554dd7`, the
same shared cloud VM as the earlier runs, system SQLite 3.45.1. Every number is provisional.
Nothing in the engine changed; this directory holds measurements only. PinDB runs use
`--key-format 2 --row-format 3 --wal 2`.

## Baseline, 1M rows, 16 MiB cache

`1m-n-r*` (PinDB) and `1m-sq-r*` (SQLite), 6 alternating rounds, `--rows 1000000 --ops 3000
--trials 3 --update-ops 10 --insert-batches 1 --cache-mib 16`, prepared path, median p50 ns:

| workload | PinDB | SQLite | PinDB speed vs SQLite |
|---|---:|---:|---:|
| pk_point | 4,942 | 3,836 | 0.78x |
| unique_point | 8,848 | 6,128 | 0.69x |
| prefix_eq16 | 6,680 | 4,362 | 0.65x |
| composite_eq_range | 4,800 | 3,029 | 0.63x |
| range32 | 8,676 | 5,586 | 0.64x |
| range1024 | 121,878 | 139,208 | 1.14x |

## Page reads per operation

Counted with `strace -e pread64` over the second trial of each workload (one run each, 3,000
operations):

| workload | PinDB | SQLite |
|---|---:|---:|
| pk_point | 0.78 | 0.72 |
| unique_point | 1.66 | 1.59 |
| prefix_eq16 | 0.57 | 0.12 |
| composite_eq_range | 0.49 | 0.03 |
| range32 | 0.51 | 0.07 |
| range1024 (per row of 1,024) | 0.16 | 0.00 |

Point lookups miss about as often as SQLite. The covering index reads miss 4 to 16 times as
often. SQLite keeps those indexes almost entirely in its 2,048-page LRU cache. PinDB's default
pool is direct-mapped (ADR 0004): each page has one slot, picked by its number, so two hot pages
that share a slot push each other out however much room is left, and leaves push out interior
pages (26 interior reloads in a prefix_eq16 trial). PinDB's file is also larger here (24,821
pages against 21,240), so its indexes take more of the cache; that part would need a key or
record layout change.

A 256 MiB run (`1m-bign`, `1m-bigsq`, 3 rounds) separates the rest: SQLite keeps the pages it
wrote while loading and misses nothing, PinDB starts its cache empty. From the two cache sizes, a
pk_point miss costs both engines about 1.7 to 1.8 us (mostly the system call), and PinDB's
lookup on cached pages costs about 3.4 us against SQLite's 2.5.

## The existing four-way pool (`--cache-ways 4`)

PinDB already has an opt-in four-way pool that evicts the least recently used leaf of a set
first. Paired against the default in the same build:

1M rows, 6 rounds, fsync replaced by a no-op (`1m-md`/`1m-mw`, `--update-ops 300
--insert-batches 20`):

| workload | direct | four-way | paired ratio | four-way faster |
|---|---:|---:|---:|---:|
| pk_point | 4,196 | 4,326 | 0.995 | 3/6 |
| unique_point | 8,152 | 8,512 | 1.020 | 2/6 |
| prefix_eq16 | 6,199 | 4,478 | 0.714 | 5/6 |
| composite_eq_range | 3,938 | 3,072 | 0.786 | 6/6 |
| range32 | 7,644 | 6,337 | 0.845 | 5/6 |
| range1024 | 117,785 | 116,884 | 0.994 | 4/6 |
| update_indexed | 94,241 | 95,697 | 1.039 | 1/6 |
| insert_indexed (per row) | 3,574 | 3,716 | 1.039 | 1/6 |
| insert_plain (per row) | 751 | 786 | 1.077 | 1/6 |

An earlier 4-round run with real flushes (`1m-wd`/`1m-ww`) gave prefix_eq16 0.66x, composite
0.74x, range32 0.72x, range1024 0.83x, with misses down about a fifth and no interior reloads.

100k rows, where everything fits (`100k-hd`/`100k-hw`, 10 rounds, reads only): every read
workload within 0.97 to 1.00 of direct mapping. A noisier 6-round run with writes
(`100k-d`/`100k-w`, fsync no-op) showed writes faster with four-way, so the 1M write result is
not settled.

ADR 0004 and the Windows study (`windows-cache-ways`) kept direct mapping as the default because
four-way recency lost when the working set sat just above the cache (48 MiB replay, 0 of 9).
Making four-way the default is a change to that decision, left to the owner.
