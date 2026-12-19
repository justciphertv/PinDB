"""Estimate of the idxbench fixture footprint under proposed compact encodings, from the
measured key format 2 accounting (density-100k.csv). Same fixture formulas as idxbench."""
import csv, sys
N = int(sys.argv[2]) if len(sys.argv) > 2 else 100_000
acc = {r["category"]: int(r["bytes"]) for r in csv.DictReader(open(sys.argv[1])) if r["format"] == "2"}
def svar_len(v):
    n = 0
    while v >> (8 * n):
        n += 1
    return 1 + n
groups = N // 16
ints = sum(svar_len(i % groups) + svar_len(i * 7919 % N) for i in range(N))  # per table
records_items, records_plain = 4 * N, N
records = records_items + records_plain
used = sum(v for k, v in acc.items() if k not in ("page headers", "unused leaf space", "interior records", "unused interior space", "pages outside the tree", "total"))
fill = used / (used + acc["unused leaf space"])
saving = {
    # Row format 3: integers as varints instead of 8 bytes (both tables).
    "row integers as varints": acc["row fixed-width columns"] - 2 * ints,
    # Row format 3: one header byte (no version byte, no null bitmap without nullable columns)
    # and 1-byte varint lengths instead of 2-byte end offsets.
    "row header and offsets": acc["row header and null bitmap"] - 2 * N * 1 + acc["row variable-column offsets"] - 2 * N * 2,
    # Record framing 2: 2-byte slots and 1-byte key lengths below 128.
    "2-byte slots": acc["slot directory"] - 2 * records,
    "1-byte key lengths": acc["key length prefixes"] - records,
}
total_saved_records = sum(saving.values())
new_used = used - total_saved_records
new_leaf = new_used / fill
fixed = acc["page headers"] + acc["interior records"] + acc["unused interior space"] + acc["pages outside the tree"]
scale = new_leaf / (used + acc["unused leaf space"])
estimate = new_leaf + fixed * scale
print(f"measured key format 2: {acc['total']} bytes; leaf fill {fill:.3f}")
for k, v in saving.items():
    print(f"  {k}: -{v} bytes ({v / (2 * N):.2f} per row)")
print(f"estimated with row format 3 + record framing 2 at the same fill: {estimate:.0f} bytes")
print(f"  at 90% leaf fill: {new_used / 0.90 + fixed * scale:.0f} bytes")
