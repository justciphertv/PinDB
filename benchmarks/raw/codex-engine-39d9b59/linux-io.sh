#!/usr/bin/env bash
# Run after Windows profiling stops. Use a fresh directory on the comparison host.
set -euo pipefail
R=benchmarks/raw/codex-engine-39d9b59
vm=pindb-linux
label=codex-engine-io-$(date -u +%Y%m%dT%H%M%SZ)
exec >> "$R/linux/io-transport.log" 2>&1
boxd machine list
[[ $(boxd machine list | awk -v vm="$vm" '$1==vm {print $2}') == stopped ]]
boxd machine start "$vm"
trap 'boxd machine stop "$vm"; boxd machine list' EXIT
boxd machine exec "$vm" -- mkdir "$label"
boxd machine cp "$R/positioned-probe.rs" "$vm:$label/probe.rs"
boxd machine cp "$R/positioned-lock-check.rs" "$vm:$label/lock-check.rs"
rc=0
boxd machine exec --timeout 180 "$vm" -- bash -c "cd $label && . ~/.cargo/env && { rustc -Vv; uname -srmo; df -h .; } > env.txt && rustc --edition=2024 -O probe.rs -o probe && ./probe fixture.bin > probe.csv && rustc --edition=2024 -O lock-check.rs -o lock-check && ./lock-check lock.bin > lock.txt" || rc=$?
boxd machine cp "$vm:$label/env.txt" "$R/linux/io-environment.txt"
boxd machine cp "$vm:$label/probe.csv" "$R/linux/positioned-linux.csv"
boxd machine cp "$vm:$label/lock.txt" "$R/linux/positioned-lock-linux.log"
printf 'probe rc=%s\n' "$rc"
exit "$rc"
