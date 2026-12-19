# B+ tree balancing evidence (Phase 13.6D, stage B)

Analysis: [docs/BTREE_BALANCING.md](../../../docs/BTREE_BALANCING.md). `pinprofile fill`,
Windows 11, i9-9900K, NVMe C: (98–100% full: commit times provisional; fill, page counts and
WAL bytes deterministic).

| File | Build |
|---|---|
| `*-base2.csv` | `c78a260` policy with occupancy instrumentation only |
| `*-nohyst.csv` | the shipped policy (run hints, redistribution, 2→3 split, merge when the pair fits) |
| `*-no3way.csv` | shipped without the 2→3 split |
| `*-b3.csv` | shipped plus rejected merge hysteresis (merge below 3/8, to ≤ 3/4 page) |
| `churn-*-hyst78.csv` | shipped plus rejected mild hysteresis (merge to ≤ 7/8 page) |
| `fill-base*.csv`, `fill-b2-100k.csv` | earlier runs: base policy and redistribution only, without counters |

`ab-{1,2,3}-*.csv`: 100k keys, three rounds in rotated order; `ab-summary-100k.csv` is
`python -I absum.py .`. `ab200-*.csv`: 200k keys, one round. `churn-{1,2,3}-*.csv`: churn only,
200k keys, alternating order.
