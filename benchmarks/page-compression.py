# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 Hive Foundry LLC
"""Offline size estimate for checkpointed 8 KiB idxbench trees. No engine changes."""
import argparse
import csv
import sys
import zlib
from pathlib import Path

PAGE = 8192


def measure(path):
    total = packed = rounded = fits = 0
    with path.open("rb") as stream:
        # Leave the WAL binding page intact.
        if len(stream.read(PAGE)) != PAGE:
            raise ValueError("missing binding page")
        while page := stream.read(PAGE):
            if len(page) != PAGE or page[:4] != b"PINP":
                raise ValueError(f"invalid tree page {total + 2}")
            payload = zlib.compress(page, 1)
            if zlib.decompress(payload) != page:
                raise ValueError("compression round trip failed")
            size = min(PAGE, len(payload) + 4)
            total += 1
            packed += size
            rounded += ((size + 4095) // 4096) * 4096
            fits += size <= 4096
    if not total:
        raise ValueError("no tree pages")
    return (path.name, zlib.ZLIB_RUNTIME_VERSION, total, fits,
            PAGE * (total + 1), PAGE + packed, PAGE + rounded)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trees", nargs="+", type=Path)
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(("fixture", "zlib", "data_pages", "fit_4k", "tree_bytes",
                     "packed_bytes", "rounded_4k_bytes"))
    for tree in parser.parse_args().trees:
        writer.writerow(measure(tree))
