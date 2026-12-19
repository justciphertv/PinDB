#!/usr/bin/env bash
# Qualify a read-only export of committed main in a new remote directory.
set -euo pipefail
base=39d9b59e447488be8a33ae32f2c92f34afd14cbe
vm=pindb-linux
label=codex-engine-39d9b59-$(date -u +%Y%m%dT%H%M%SZ)
E=D:/pindb-build/codex-engine
R=benchmarks/raw/codex-engine-39d9b59/linux
mkdir -p "$R"
log=$R/transport.log
exec >> "$log" 2>&1
[[ $(git rev-parse HEAD) == "$base" ]]
boxd machine list
[[ $(boxd machine list | awk -v vm="$vm" '$1==vm {print $2}') == stopped ]]
git archive --format=tar.gz --output="$E/$label.tar.gz" "$base"
sha256sum "$E/$label.tar.gz"
boxd machine start "$vm"
trap 'boxd machine stop "$vm"; boxd machine list' EXIT
boxd machine exec "$vm" -- mkdir "$label"
boxd machine cp "$E/$label.tar.gz" "$vm:$label/source.tar.gz"
boxd machine cp "$R/remote-gate.sh" "$vm:$label/gate.sh"
rc=0
boxd machine exec --timeout 900 "$vm" -- bash "$label/gate.sh" "$label" "$base" || rc=$?
boxd machine cp -r "$vm:$label/results" "$R/"
printf 'remote command rc=%s\n' "$rc"
exit "$rc"
