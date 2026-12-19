# Linux qualification at 93aa3a5

boxd VM `pindb-linux` (Ubuntu 24.04, 4 vCPU, 16 GiB, rustc 1.98.1), source from `git archive 93aa3a5`.
Covers the Phase 13.6D changes from 2beb02e onward.

- fmt, clippy `-D warnings`: clean.
- Tests: 690 passed, 0 failed in each of kf1, kf1 + all other features, kf2 (`test-key-format-2`), all features. Doctests 6.
- Stress: kf1 lib 10x, kf2 lib 10x, pinsql kf2 constraint/index suites 3x: all passed.
- Fuzz: sql_exec 900 s 211,348,615 execs; compact_key 900 s 418,922,844 execs; every target ~53 s. 0 panics, hangs, allocation failures.
- pinpower kill cycles: 20, PASS; every acknowledged commit recovered.

VM timings are not comparable with local NVMe or HDD numbers.
