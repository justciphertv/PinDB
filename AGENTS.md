# PinDB engineering directives

Standing instructions from the project owner (Hive Foundry LLC) for anyone, human or agent,
changing this repository. They override defaults. Phase-specific instructions arrive with each
assignment; these hold across phases.

## Product

- PinDB is an original, MPL-2.0, Rust embedded SQL database meant to be a faster, more
  efficient, secure and reliable alternative to SQLite.
- **Outperforming SQLite is a release requirement.** The gate is
  [docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md](docs/COMPETITIVE_PERFORMANCE_REQUIREMENTS.md).
  Do not recommend a public release because features work or because a few benchmarks win. Do
  not lower a requirement without the owner's explicit revision.
- Performance never comes at the expense of transaction correctness, durability, integrity,
  memory safety or the documented isolation guarantees.
- Do not begin a new phase (currently Phase 14), publish, tag a release or claim production
  readiness without explicit authorization.

## Correctness and durability

- Keep the two-flush durable commit as the default. The Windows direct journal stays opt-in and
  experimental until it passes physical power-loss qualification on real hardware.
- Never remove a persistence barrier without a demonstrated replacement guarantee, and never
  acknowledge a commit before its persistence conditions hold.
- Distinguish modeled recovery, process termination, OS crash and physical power loss. Physical
  power-loss testing is **not done**; never report it as done.
- No new or changed on-disk format without a written specification, version identification,
  compatibility and migration rules, recovery and corruption validation, and the owner's
  approval before it becomes the default. Never silently reinterpret an existing file.
- No JSON, TOON or other text encodings inside the storage engine. SQLite is used only for
  benchmarks and differential tests, never as internal storage, and its code is never copied.
- Safe Rust unless a substantial measured benefit is impossible otherwise; any `unsafe` needs
  documented invariants, focused tests and independent review.

## Workflow

- Commit straight to `main` and push; no feature branches for now. Every commit message ends
  with the attribution trailer the session specifies.
- **Never push unqualified code.** Qualify the exact committed revision from a clean worktree
  (`D:/pindb-build/gate-wt.sh <worktree> <target-dir> <log>`); do not edit a tree while a gate
  runs against it.
- Gate = `scripts/gate.sh <worktree> <target-dir>`: every step of `.github/workflows/ci.yml`
  (fmt, Clippy with default and all features, tests with default, all and
  `pincore/windows-direct-journal` features, doc tests, the quickstart and the PinBench smoke
  tests) plus Clippy for `x86_64-pc-windows-msvc` and `aarch64-apple-darwin`. A gate that skips
  any of these is not a gate. Linux qualification runs on the boxd VM `pindb-linux`; stop it
  afterwards.
- **CI must be green on Linux, macOS and Windows.** After every push, wait for its run
  (`scripts/ci-wait.sh <commit>`) before calling the work done. A red run is fixed before any
  other work, and nothing but the fix is pushed on top of it. (Owner, Dec 31, 2026: "Check CI
  before every push".)
- Chains that can lead to a commit or push must fail fast (`cmd || exit 1` per step).
- Build output and scratch go on `D:/pindb-build` (`CARGO_TARGET_DIR`, `TMP`, `TEMP`); C: is
  nearly full. Benchmarks that need the NVMe drive put scratch on C: and remove it afterwards.
- Do not delete worktrees, user files or evidence without authorization.
- Keep commits independently reviewable; one architectural change per commit.

## Evidence

- Each change: baseline, profile, short design, isolated change, targeted tests, paired
  alternating-order benchmark, regression review, gate, docs, commit.
- Keep raw benchmark results, including losses and rejected experiments, under
  `benchmarks/raw/`. Remove experimental code that is rejected; keep its measurements.
- SQLite comparisons use matched schemas, seeds, operation counts, cache budgets, durability
  (`synchronous=FULL`), checkpoint policies and devices, with alternating order and repeated
  rounds. Never pick a weak SQLite configuration.
- Label storage-sensitive numbers **provisional** while the measured drive has less than
  15–20% free space. Never present provisional numbers as release evidence.
- Report missed targets and failed experiments plainly. Absence of observed failures is not
  proof of correctness.
