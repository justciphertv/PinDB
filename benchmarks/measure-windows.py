# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 Hive Foundry LLC
"""Measure Windows process-wide CPU, memory, and logical I/O around a benchmark."""

import csv
import ctypes as ct
from ctypes import wintypes as win
from pathlib import Path
import subprocess
import sys
import time


class Memory(ct.Structure):
    _fields_ = [("size", win.DWORD), ("page_faults", win.DWORD)] + [
        (field, ct.c_size_t)
        for field in (
            "peak_working_set", "working_set", "peak_paged_pool", "paged_pool",
            "peak_nonpaged_pool", "nonpaged_pool", "pagefile", "peak_pagefile",
            "private_bytes",
        )
    ]


class IO(ct.Structure):
    _fields_ = [
        (field, ct.c_uint64)
        for field in ("read_ops", "write_ops", "other_ops", "read_bytes", "write_bytes", "other_bytes")
    ]


def file_time_ns(value):
    return ((value.dwHighDateTime << 32) | value.dwLowDateTime) * 100


kernel = ct.WinDLL("kernel32", use_last_error=True)
psapi = ct.WinDLL("psapi", use_last_error=True)
psapi.GetProcessMemoryInfo.argtypes = [win.HANDLE, ct.POINTER(Memory), win.DWORD]
psapi.GetProcessMemoryInfo.restype = win.BOOL
kernel.GetProcessIoCounters.argtypes = [win.HANDLE, ct.POINTER(IO)]
kernel.GetProcessIoCounters.restype = win.BOOL
kernel.GetProcessTimes.argtypes = [win.HANDLE] + [ct.POINTER(win.FILETIME)] * 4
kernel.GetProcessTimes.restype = win.BOOL


def measure(prefix, command):
    memory = Memory()
    memory.size = ct.sizeof(memory)
    peak = faults = 0
    start = time.perf_counter_ns()
    with prefix.with_suffix(".csv").open("wb") as out, prefix.with_suffix(".stderr.txt").open("wb") as err:
        with subprocess.Popen(command, stdout=out, stderr=err) as process:
            # Windows Popen keeps a process handle open until it is closed.
            handle = win.HANDLE(int(process._handle))
            while True:
                if psapi.GetProcessMemoryInfo(handle, ct.byref(memory), memory.size):
                    peak = max(peak, memory.peak_working_set)
                    faults = max(faults, memory.page_faults)
                if process.poll() is not None:
                    break
                time.sleep(0.005)
            if process.returncode or not peak:
                raise RuntimeError(f"{command[0]} exited {process.returncode}, peak working set {peak}")
            io = IO()
            times = [win.FILETIME() for _ in range(4)]
            if not kernel.GetProcessIoCounters(handle, ct.byref(io)):
                raise ct.WinError(ct.get_last_error())
            if not kernel.GetProcessTimes(handle, *(ct.byref(value) for value in times)):
                raise ct.WinError(ct.get_last_error())
    metrics = {
        "wall_ns_including_monitor": time.perf_counter_ns() - start,
        "cpu_kernel_ns": file_time_ns(times[2]),
        "cpu_user_ns": file_time_ns(times[3]),
        "peak_working_set_bytes": peak,
        "process_page_faults": faults,
        **{name: getattr(io, name) for name, _ in IO._fields_},
    }
    with prefix.with_suffix(".process.csv").open("w", newline="", encoding="utf-8") as out:
        writer = csv.writer(out)
        writer.writerow(("property", "value"))
        writer.writerows(metrics.items())


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.platform != "win32":
        raise SystemExit("usage on Windows: measure-windows.py OUTPUT_PREFIX PROGRAM [ARGS...]")
    measure(Path(sys.argv[1]), sys.argv[2:])
