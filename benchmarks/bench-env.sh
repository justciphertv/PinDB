#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Linux counterpart of bench-env.ps1. Records the storage device and CPU budget
# behind a benchmark work directory and refuses to start when free space is
# below a floor. Output is one CSV header + one row, meant to be saved next to
# the raw benchmark CSVs.
#
#   benchmarks/bench-env.sh /mnt/nvme/pindb-ab 4 > env.csv
set -eu

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "usage: $0 WORK_DIR [MIN_FREE_GIB]" >&2
    exit 64
fi
work_dir=$(cd -- "$1" && pwd -P)
min_free_gib=${2:-4}

# Quote a field for CSV: wrap in double quotes and double any inside.
csv() { printf '"%s"' "$(printf '%s' "$1" | tr '\n' ' ' | sed 's/"/""/g')"; }

source_dev=$(findmnt -n -o SOURCE --target "$work_dir" || echo unknown)
filesystem=$(findmnt -n -o FSTYPE --target "$work_dir" || echo unknown)
mount_point=$(findmnt -n -o TARGET --target "$work_dir" || echo unknown)

# Walk from the mounted device to its physical disk. Overlay, tmpfs and network
# file systems have no block device, so their disk fields stay "unknown".
# Media comes from the kernel's rotational flag, which virtual disks often
# report as HDD whatever backs them; read it together with bus.
model=unknown bus=unknown media=unknown
dev=${source_dev%%\[*}
if [ -b "$dev" ]; then
    disk=$(lsblk -n -s -o NAME,TYPE "$dev" 2>/dev/null | awk '$2 == "disk" { print $1; exit }' | sed 's/^[^[:alnum:]]*//')
    if [ -n "$disk" ]; then
        model=$(lsblk -d -n -o MODEL "/dev/$disk" 2>/dev/null | sed 's/[[:space:]]*$//')
        bus=$(lsblk -d -n -o TRAN "/dev/$disk" 2>/dev/null | sed 's/[[:space:]]*$//')
        case $(lsblk -d -n -o ROTA "/dev/$disk" 2>/dev/null | tr -d '[:space:]') in
            0) media=SSD ;;
            1) media=HDD ;;
        esac
        [ -n "$model" ] || model=unknown
        [ -n "$bus" ] || bus=unknown
    fi
fi

read -r size_kib free_kib <<EOF
$(df -Pk -- "$work_dir" | awk 'NR == 2 { print $2, $4 }')
EOF
size_gib=$(awk -v k="$size_kib" 'BEGIN { printf "%.1f", k / 1048576 }')
free_gib=$(awk -v k="$free_kib" 'BEGIN { printf "%.2f", k / 1048576 }')

os=unknown
if [ -r /etc/os-release ]; then
    os=$(. /etc/os-release && printf '%s' "${PRETTY_NAME:-${NAME:-unknown}}")
fi
kernel=$(uname -r)
cpu=$(awk -F': ' '/^model name/ { print $2; exit }' /proc/cpuinfo 2>/dev/null)
[ -n "$cpu" ] || cpu=$(uname -m)
online_cpus=$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo unknown)

# A cgroup v2 CPU quota ("max" when unlimited) caps a VM or container below its
# visible CPU count, so record it with the CPUs.
cpu_quota=unknown
if [ -r /sys/fs/cgroup/cpu.max ]; then
    cpu_quota=$(cat /sys/fs/cgroup/cpu.max)
fi
governor=$(cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_governor 2>/dev/null || echo unknown)

echo "timestamp_utc,work_dir,mount_point,source,filesystem,model,bus,media,size_gib,free_gib,os,kernel,cpu,online_cpus,cpu_quota,governor"
printf '%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s,%s\n' \
    "$(csv "$(date -u +%Y-%m-%dT%H:%M:%SZ)")" "$(csv "$work_dir")" "$(csv "$mount_point")" \
    "$(csv "$source_dev")" "$(csv "$filesystem")" "$(csv "$model")" "$(csv "$bus")" \
    "$(csv "$media")" "$(csv "$size_gib")" "$(csv "$free_gib")" "$(csv "$os")" \
    "$(csv "$kernel")" "$(csv "$cpu")" "$(csv "$online_cpus")" "$(csv "$cpu_quota")" \
    "$(csv "$governor")"

if awk -v f="$free_gib" -v m="$min_free_gib" 'BEGIN { exit !(f < m) }'; then
    echo "only $free_gib GiB free under $work_dir (floor $min_free_gib GiB); refusing to benchmark" >&2
    exit 2
fi
