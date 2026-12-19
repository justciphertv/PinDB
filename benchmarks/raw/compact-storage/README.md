# compact-storage raw data (Stage C2)

Fixture: `idxbench`, 100,000 rows in each of `items` (three secondary indexes) and `plain`, key
format 2, loaded in 800-row transactions, checkpointed. Build: release, Windows 11, i9-9900K.
Scratch (fixture build and the 70-second runs) was on a **USB HDD (D:)**; every timing in these
files is CPU-only (in-memory pages, no I/O), so the drive does not enter them. Nothing here is a
release measurement.

| File | Tool | Content |
|---|---|---|
| `accounting-100k.csv` | `pinprofile density` | `format,category,bytes,bytes_per_row` for key formats 1 and 2. Every byte of the tree file is attributed from a page-by-page walk; categories sum to the file size (33,218,560 / 24,510,464). The tool fails otherwise. Format 2 is the 24.5 MB file. |
| `compactproto-100k.csv`, `-run2`, `-run3` | `pinprofile compactproto` | `section,name,metric,value`. Three complete runs (deterministic sizes are identical; timings vary ~5%). |

`compactproto` sections: `fixture` (tree shape); `rowsize` (row bytes per variant); `fill`
(per-namespace leaf fill and calibrated packing limit); `model` (validation of the size model
against the actual current file: −0.23%); `size` (per variant: leaf/interior pages and file
bytes at the calibrated fill, 90% and 100%, × SQLite 17,055,744); `account` (byte accounting of
the modelled file for `current`, `R3+F2`, `R3+P16`, `R3+P16d`; sums to the modelled size);
`verify` (pages and records round-tripped per variant; max directory offset); `rowdecode`,
`search`, `scan` (CPU timings, ns); `delta` (bytes and runs changed by one insert);
`limits` (16-bit offsets per page size).

Variant names: `R3` row format 3, `R3o` with offset table, `F2` record framing 2 with 2-byte
slots (`F2d` derived lengths), `P8/P16/P32` prefix groups of that limit (`P16d` derived lengths).

Reproduce: `PINBENCH_WORK_DIR=<dir> pinprofile density` and `... compactproto`
(`PINPROFILE_ROWS` default 100000; do not run 1M+ with this tool). The prototype changes no
engine code.
