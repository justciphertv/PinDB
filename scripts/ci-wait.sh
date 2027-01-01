#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Copyright © 2026 Hive Foundry LLC
#
# Waits for the GitHub Actions CI run of a pushed commit and reports each job. Exits 0 only when
# every job succeeded. Needs the GitHub CLI (`gh`) signed in with read access to the repository.
#
# Usage: scripts/ci-wait.sh [commit] [timeout-seconds]   (defaults: HEAD, 3600)
set -euo pipefail

sha=$(git rev-parse "${1:-HEAD}")
deadline=$(( $(date +%s) + ${2:-3600} ))
# owner/repo from the origin remote (https or ssh form).
repo=$(git remote get-url origin | sed -E 's#^(https://[^/]+/|git@[^:]+:)##; s#\.git$##')

run_id=""
while :; do
  if [ -z "$run_id" ]; then
    run_id=$(gh api "repos/$repo/actions/runs?head_sha=$sha&per_page=1" --jq '.workflow_runs[0].id // empty')
  fi
  if [ -n "$run_id" ]; then
    status=$(gh api "repos/$repo/actions/runs/$run_id" --jq .status)
    [ "$status" = completed ] && break
  fi
  if [ "$(date +%s)" -ge "$deadline" ]; then
    echo "timed out waiting for CI on ${sha:0:7} (run ${run_id:-not started})" >&2
    exit 2
  fi
  sleep 30
done

gh api "repos/$repo/actions/runs/$run_id/jobs" --jq '.jobs[] |
  "\(.name): \(.conclusion)" + (
    [.steps[] | select(.conclusion == "failure") | .name] | if length > 0 then " (failed: " + join(", ") + ")" else "" end
  )'
conclusion=$(gh api "repos/$repo/actions/runs/$run_id" --jq .conclusion)
echo "CI on ${sha:0:7}: $conclusion"
[ "$conclusion" = success ]
