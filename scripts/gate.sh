#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Copyright © 2026 Hive Foundry LLC
#
# The full pre-push check: every step of .github/workflows/ci.yml that can run on this machine,
# plus Clippy for the Windows and macOS targets, so a push is not the first time those are
# checked. Run it against a clean worktree of the exact commit to push.
#
# Usage: scripts/gate.sh [worktree] [target-dir]   (defaults: this checkout, its target/)
#
# Environment:
#   GATE_CROSS_TARGETS  targets to lint besides the host (default
#                       "x86_64-pc-windows-msvc aarch64-apple-darwin"). Each must be installed
#                       (`rustup target add ...`); a missing one fails the gate unless
#                       GATE_SKIP_MISSING_TARGETS=1.
#
# Prints GATE PASSED on success and stops at the first failing step.
set -euo pipefail

worktree=${1:-$(cd "$(dirname "$0")/.." && pwd)}
cd "$worktree"
if [ -n "${2:-}" ]; then export CARGO_TARGET_DIR="$2"; fi
cross=${GATE_CROSS_TARGETS:-x86_64-pc-windows-msvc aarch64-apple-darwin}

step() {
  echo "== $*"
  "$@"
}

echo "commit $(git rev-parse --short HEAD)$(git diff --quiet || echo -dirty)"

# As CI, in its order.
step cargo fmt --all --check
step cargo clippy --workspace --all-targets --locked --offline -- -D warnings
step cargo clippy --workspace --all-targets --all-features --locked --offline -- -D warnings
step cargo test --workspace --all-targets --locked --offline
step cargo test --workspace --all-targets --all-features --locked --offline
step cargo test --workspace --doc --locked --offline
step cargo run -p pinsql --example quickstart --locked --offline
for smoke in "--smoke" "--wal --smoke" "--wal --borrowed --reads-only --smoke" "--storage --smoke" \
  "--mixed --smoke" "--queue --smoke"; do
  # shellcheck disable=SC2086
  step cargo run --release -p pincore --example pinbench --locked --offline -- $smoke
done
step cargo test --workspace --all-targets --locked --offline --features pincore/windows-direct-journal

# Lint for the other operating systems CI runs on. Code behind `cfg(windows)` or
# `cfg(target_os = ...)` is only compiled, and only warns, when built for that target.
installed=$(rustup target list --installed 2>/dev/null || true)
for target in $cross; do
  if ! grep -qx "$target" <<<"$installed"; then
    if [ "${GATE_SKIP_MISSING_TARGETS:-0}" = 1 ]; then
      echo "== SKIPPED: $target is not installed (rustup target add $target)"
      continue
    fi
    echo "error: $target is not installed; run: rustup target add $target" >&2
    exit 1
  fi
  step cargo clippy --workspace --all-targets --locked --offline --target "$target" -- -D warnings
  step cargo clippy --workspace --all-targets --all-features --locked --offline --target "$target" -- -D warnings
done

echo GATE PASSED
