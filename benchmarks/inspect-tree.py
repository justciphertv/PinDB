# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 Hive Foundry LLC
import argparse
import csv
import struct
import sys
from pathlib import Path

def analyze(path, size, relational=False):
    capacity = size - 64
    file_bytes = path.stat().st_size
    assert file_bytes % size == 0
    counts = dict(tree_file_bytes=file_bytes, physical_pages=file_bytes//size,
                  leaf_pages=0, interior_pages=0, free_pages=0, depth=0,
                  entries=0, slot_bytes=0, record_header_bytes=0,
                  leaf_key_bytes=0, leaf_value_bytes=0, interior_key_bytes=0,
                  child_ref_bytes=0, contiguous_free_bytes=0, fragmented_bytes=0)
    occupancy = []
    leaf_free = interior_free = 0
    relation = dict(catalog_entries=0, catalog_leaf_key_bytes=0,
                    catalog_leaf_value_bytes=0, row_entries=0,
                    row_namespace_bytes=0, row_primary_key_bytes=0, row_value_bytes=0)
    marker = False
    for page in pages(path, size):
        assert page[:4] == b"PINP"
        if page[6] == 2:
            counts["free_pages"] += 1
            continue
        kind = page[32]
        level = struct.unpack_from("<H", page, 34)[0]
        counts["depth"] = max(counts["depth"], level + 1)
        area = page[56:]
        slots, heap = struct.unpack_from("<HH", area)
        counts["slot_bytes"] += 4 * slots
        counts["record_header_bytes"] += 2 * slots
        live = 0
        for index in range(slots):
            offset, length = struct.unpack_from("<HH", area, 8 + 4 * index)
            key_bytes = struct.unpack_from("<H", area, offset)[0]
            live += length
            if kind == 1:
                counts["leaf_key_bytes"] += key_bytes
                value_bytes = length - key_bytes - 2
                counts["leaf_value_bytes"] += value_bytes
                if relational:
                    key_start = offset + 2
                    key = area[key_start:key_start + key_bytes]
                    if key[:1] == b"\x20" and key_bytes > 9:
                        relation["row_entries"] += 1
                        relation["row_namespace_bytes"] += 9
                        relation["row_primary_key_bytes"] += key_bytes - 9
                        relation["row_value_bytes"] += value_bytes
                    else:
                        relation["catalog_entries"] += 1
                        relation["catalog_leaf_key_bytes"] += key_bytes
                        relation["catalog_leaf_value_bytes"] += value_bytes
                        if key == b"\x00":
                            start = key_start + key_bytes
                            marker = area[start:start + 6] == b"PNRC\x01\x00"
            else:
                assert kind == 2
                counts["interior_key_bytes"] += key_bytes
                counts["child_ref_bytes"] += length - key_bytes - 2
        free_bytes = heap - (8 + 4 * slots)
        counts["contiguous_free_bytes"] += free_bytes
        counts["fragmented_bytes"] += len(area) - heap - live
        if kind == 1:
            counts["entries"] += slots
            counts["leaf_pages"] += 1
            leaf_free += free_bytes
            occupancy.append((live + 4 * slots) / capacity)
        else:
            counts["interior_pages"] += 1
            interior_free += free_bytes
    counts["fixed_node_bytes"] = 64 * (counts["leaf_pages"] + counts["interior_pages"])
    counts["binding_bytes"] = size
    counts["free_slot_bytes"] = counts["free_pages"] * size
    accounted = sum(value for key, value in counts.items() if key.endswith("_bytes") and key != "tree_file_bytes")
    assert accounted == file_bytes, (accounted, file_bytes)
    # These subtotals are already included in contiguous_free_bytes.
    counts.update(leaf_contiguous_free_bytes=leaf_free,
                  interior_contiguous_free_bytes=interior_free)
    if relational:
        if not marker:
            raise ValueError("expected a revision-1 relational catalog marker")
        counts.update(relation)
    counts.update(leaf_min=min(occupancy), leaf_mean=sum(occupancy)/len(occupancy), leaf_max=max(occupancy))
    return counts

def pages(path, size):
    with path.open("rb") as stream:
        stream.seek(size)  # page 1 binds the WAL
        while page := stream.read(size):
            assert len(page) == size
            yield page

writer = csv.writer(sys.stdout, lineterminator="\n")
writer.writerow(("property", "value"))
parser = argparse.ArgumentParser(description="Attribute bytes in a checkpointed PinBench tree image.")
parser.add_argument("tree", type=Path)
parser.add_argument("--page-size", type=int, choices=(4096, 8192, 16384, 32768), default=8192)
parser.add_argument("--relational", action="store_true",
                    help="break down leaf bytes for a revision-1 relational fixture")
args = parser.parse_args()
writer.writerows(analyze(args.tree, args.page_size, args.relational).items())
