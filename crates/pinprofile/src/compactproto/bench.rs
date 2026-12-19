// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! CPU-only micro-benchmarks and page-mutation model for `compactproto`.

use std::{hint::black_box, time::Instant};

use pincore::{
    relational::{RowLayout, ValueRef},
    slotted::SlottedPage,
};

use super::{
    Dataset, Fixture, Group, Ns, PAGE, Rec, RowKind, emit, leaf, leaf::Framing, pack, row3::Schema,
    schema_of,
};
use crate::fixture::BenchResult;

/// Median of seven timed runs, in nanoseconds per operation.
fn median_ns(ops: usize, mut run: impl FnMut() -> u64) -> f64 {
    let mut samples = Vec::new();
    black_box(run());
    for _ in 0..7 {
        let start = Instant::now();
        black_box(run());
        samples.push(start.elapsed().as_nanos() as f64 / ops as f64);
    }
    samples.sort_by(f64::total_cmp);
    samples[3]
}

fn weight(value: ValueRef<'_>) -> u64 {
    match value {
        ValueRef::Int64(v) => v as u64,
        ValueRef::Text(t) => t.len() as u64,
        _ => 0,
    }
}

pub fn run(
    fixture: &Fixture,
    datasets: &[Dataset],
    groups: &[Group],
    limits: &[usize],
    _rows: u64,
) -> BenchResult<()> {
    rows(fixture, datasets)?;
    searches(datasets, groups, limits)?;
    scans(datasets, groups, limits);
    deltas(datasets, groups, limits)?;
    page_size_limits(&datasets[RowKind::R3 as usize]);
    Ok(())
}

fn rows(fixture: &Fixture, datasets: &[Dataset]) -> BenchResult<()> {
    let items = |row: RowKind| -> Vec<(&[u8], &[u8])> {
        datasets[row as usize]
            .recs
            .iter()
            .filter(|r| r.ns == Ns::ItemsRow)
            .map(|r| (r.key.as_slice(), r.value.as_slice()))
            .collect()
    };
    let (r2, r3, r3o) = (items(RowKind::R2), items(RowKind::R3), items(RowKind::R3o));
    let layout: &RowLayout = &fixture.layout;
    let s3: &Schema = &datasets[RowKind::R3 as usize].registry.schema;
    let s3o: &Schema = &datasets[RowKind::R3o as usize].registry.schema;
    let _ = schema_of;
    let n = r2.len();
    emit("rowdecode", "all", "rows", n);
    let current_full = median_ns(n, || {
        let mut sink = 0;
        for (key, value) in &r2 {
            let row = layout.decode(key, value).unwrap();
            for i in 0..5 {
                sink += weight(row.get(i).unwrap());
            }
        }
        sink
    });
    let full = |schema: &Schema, rows: &[(&[u8], &[u8])]| {
        let mut out = Vec::new();
        median_ns(n, || {
            let mut sink = 0;
            for (key, value) in rows {
                schema.decode(value, &mut out).unwrap();
                sink += super::pk_of(key).unwrap() as u64;
                for v in &out[1..] {
                    sink += weight(*v);
                }
            }
            sink
        })
    };
    emit(
        "rowdecode",
        "full_row_current",
        "ns_per_row",
        format!("{current_full:.1}"),
    );
    emit(
        "rowdecode",
        "full_row_R3",
        "ns_per_row",
        format!("{:.1}", full(s3, &r3)),
    );
    emit(
        "rowdecode",
        "full_row_R3o",
        "ns_per_row",
        format!("{:.1}", full(s3o, &r3o)),
    );
    for (col, name) in [(2usize, "grp"), (3, "score"), (4, "note")] {
        let current = median_ns(n, || {
            let mut sink = 0;
            for (key, value) in &r2 {
                sink += weight(layout.decode(key, value).unwrap().get(col).unwrap());
            }
            sink
        });
        let direct = |schema: &Schema, rows: &[(&[u8], &[u8])]| {
            median_ns(n, || {
                let mut sink = 0;
                for (_, value) in rows {
                    sink += weight(schema.column(value, col).unwrap());
                }
                sink
            })
        };
        let validated = {
            let mut out = Vec::new();
            median_ns(n, || {
                let mut sink = 0;
                for (_, value) in &r3 {
                    s3.decode(value, &mut out).unwrap();
                    sink += weight(out[col]);
                }
                sink
            })
        };
        emit(
            "rowdecode",
            &format!("column_{name}_current"),
            "ns_per_row",
            format!("{current:.1}"),
        );
        emit(
            "rowdecode",
            &format!("column_{name}_R3_skip_walk"),
            "ns_per_row",
            format!("{:.1}", direct(s3, &r3)),
        );
        emit(
            "rowdecode",
            &format!("column_{name}_R3o_direct"),
            "ns_per_row",
            format!("{:.1}", direct(s3o, &r3o)),
        );
        emit(
            "rowdecode",
            &format!("column_{name}_R3_validated"),
            "ns_per_row",
            format!("{validated:.1}"),
        );
    }
    Ok(())
}

struct Packed {
    area: Vec<u8>,
    keys: Vec<Vec<u8>>,
}

/// Up to `count` evenly spaced packed pages of namespace `ns` (calibrated fill) in `framing`.
fn packed_pages(
    data: &Dataset,
    groups: &[Group],
    limits: &[usize],
    ns: Ns,
    framing: Framing,
    count: usize,
) -> Vec<Packed> {
    let mut pages = Vec::new();
    for (g, &limit) in groups.iter().zip(limits) {
        if g.ns != ns {
            continue;
        }
        let recs = &data.recs[g.range.0..g.range.1];
        let ranges = pack(framing, &data.registry, recs, limit);
        let step = (ranges.len() / count).max(1);
        for &(s, e) in ranges.iter().step_by(step).take(count) {
            let refs: Vec<(&[u8], &[u8])> = recs[s..e]
                .iter()
                .map(|r| (r.key.as_slice(), r.value.as_slice()))
                .collect();
            let area = leaf::encode_area(framing, Some(&data.registry), PAGE, &refs).unwrap();
            pages.push(Packed {
                area,
                keys: recs[s..e].iter().map(|r| r.key.clone()).collect(),
            });
        }
    }
    pages
}

fn searches(datasets: &[Dataset], groups: &[Group], limits: &[usize]) -> BenchResult<()> {
    let candidates: [(&str, RowKind, Framing); 7] = [
        ("current", RowKind::R2, Framing::Current),
        ("F2+S2", RowKind::R2, Framing::F2 { derived: false }),
        (
            "P16",
            RowKind::R2,
            Framing::Prefix {
                derived: false,
                group: 16,
            },
        ),
        ("R3+F2", RowKind::R3, Framing::F2 { derived: false }),
        (
            "R3+P8",
            RowKind::R3,
            Framing::Prefix {
                derived: false,
                group: 8,
            },
        ),
        (
            "R3+P16",
            RowKind::R3,
            Framing::Prefix {
                derived: false,
                group: 16,
            },
        ),
        (
            "R3+P32",
            RowKind::R3,
            Framing::Prefix {
                derived: false,
                group: 32,
            },
        ),
    ];
    for ns in [Ns::ItemsRow, Ns::ByEmail, Ns::ByGrpScore, Ns::ByScore] {
        for (name, row, framing) in candidates {
            let data = &datasets[row as usize];
            let pages = packed_pages(data, groups, limits, ns, framing, 48);
            let lookups: usize = pages.iter().map(|p| p.keys.len()).sum();
            let mut scratch = Vec::new();
            // Comparisons per lookup (untimed).
            let mut compares = 0usize;
            for page in &pages {
                for key in &page.keys {
                    let (found, c) =
                        leaf::search(&page.area, Some(&data.registry), key, &mut scratch).unwrap();
                    assert!(found.is_some());
                    compares += c;
                }
            }
            let proto = median_ns(lookups, || {
                let mut sink = 0u64;
                for page in &pages {
                    let n = page.keys.len();
                    for i in 0..n {
                        let key = &page.keys[(i * 7919 + 13) % n];
                        let (found, _) =
                            leaf::search(&page.area, Some(&data.registry), key, &mut scratch)
                                .unwrap();
                        sink += found.map_or(0, |(s, e)| (e - s) as u64);
                    }
                }
                sink
            });
            emit(
                "search",
                &format!("{}:{name}", ns.name()),
                "pages",
                pages.len(),
            );
            emit(
                "search",
                &format!("{}:{name}", ns.name()),
                "compares_per_lookup",
                format!("{:.2}", compares as f64 / lookups as f64),
            );
            emit(
                "search",
                &format!("{}:{name}", ns.name()),
                "ns_per_lookup",
                format!("{proto:.1}"),
            );
            emit(
                "search",
                &format!("{}:{name}", ns.name()),
                "ns_per_compare",
                format!("{:.1}", proto * lookups as f64 / compares as f64),
            );
            if framing == Framing::Current {
                // The engine's own slotted page, as `Node::search` uses it.
                let engine: Vec<(SlottedPage, &Packed)> = pages
                    .iter()
                    .map(|p| (SlottedPage::decode(&p.area).unwrap(), p))
                    .collect();
                let ns_engine = median_ns(lookups, || {
                    let mut sink = 0u64;
                    for (page, packed) in &engine {
                        let n = packed.keys.len();
                        for i in 0..n {
                            let key = &packed.keys[(i * 7919 + 13) % n];
                            sink += leaf::search_current(page, key).unwrap_or(0) as u64;
                        }
                    }
                    sink
                });
                emit(
                    "search",
                    &format!("{}:current(engine SlottedPage)", ns.name()),
                    "ns_per_lookup",
                    format!("{ns_engine:.1}"),
                );
            }
        }
    }
    Ok(())
}

/// Sequential scan cost: every record of 48 packed pages per namespace, key and value borrowed.
fn scans(datasets: &[Dataset], groups: &[Group], limits: &[usize]) {
    let candidates: [(&str, RowKind, Framing); 4] = [
        ("current", RowKind::R2, Framing::Current),
        ("R3+F2", RowKind::R3, Framing::F2 { derived: false }),
        (
            "R3+P16",
            RowKind::R3,
            Framing::Prefix {
                derived: false,
                group: 16,
            },
        ),
        (
            "R3+P16d",
            RowKind::R3,
            Framing::Prefix {
                derived: true,
                group: 16,
            },
        ),
    ];
    for ns in [Ns::ItemsRow, Ns::ByEmail, Ns::ByGrpScore, Ns::ByScore] {
        for (name, row, framing) in candidates {
            let data = &datasets[row as usize];
            let pages = packed_pages(data, groups, limits, ns, framing, 48);
            let records: usize = pages.iter().map(|p| p.keys.len()).sum();
            let mut scratch = Vec::new();
            let ns_per_record = median_ns(records, || {
                let mut sink = 0u64;
                for page in &pages {
                    leaf::for_each(&page.area, Some(&data.registry), &mut scratch, |k, v| {
                        sink += (k.len() + v.len()) as u64 + u64::from(k[k.len() - 1]);
                    })
                    .unwrap();
                }
                sink
            });
            emit(
                "scan",
                &format!("{}:{name}", ns.name()),
                "ns_per_record",
                format!("{ns_per_record:.1}"),
            );
        }
    }
}
fn diff(before: &[u8], after: &[u8]) -> (usize, usize) {
    let (mut bytes, mut runs, mut in_run) = (0, 0, false);
    for (a, b) in before.iter().zip(after) {
        if a != b {
            bytes += 1;
            if !in_run {
                runs += 1;
                in_run = true;
            }
        } else {
            in_run = false;
        }
    }
    (bytes, runs)
}

#[derive(Default)]
struct Delta {
    changed: usize,
    runs: usize,
    compactions: usize,
    n: usize,
}

impl Delta {
    fn add(&mut self, before: &[u8], after: Option<Vec<u8>>) {
        self.n += 1;
        match after {
            Some(after) => {
                let (b, r) = diff(before, &after);
                self.changed += b;
                self.runs += r;
            }
            None => self.compactions += 1,
        }
    }
    fn report(&self, name: &str) {
        let done = (self.n - self.compactions).max(1) as f64;
        emit("delta", name, "inserts", self.n);
        emit(
            "delta",
            name,
            "avg_changed_bytes",
            format!("{:.1}", self.changed as f64 / done),
        );
        emit(
            "delta",
            name,
            "avg_changed_runs",
            format!("{:.2}", self.runs as f64 / done),
        );
        emit(
            "delta",
            name,
            "needs_compaction_fraction",
            format!("{:.4}", self.compactions as f64 / self.n as f64),
        );
    }
}

/// Models one insert into a packed area for the 2-byte-slot layouts and returns the new image,
/// or `None` when the contiguous gap is too small and the page would have to compact.
fn model_insert(
    area: &[u8],
    framing: Framing,
    oracle: &dyn leaf::Oracle,
    index: usize,
    recs: &[Rec],
    chunk: usize,
    split: bool,
) -> Option<Vec<u8>> {
    let count = usize::from(u16::from_le_bytes([area[0], area[1]]));
    let heap = usize::from(u16::from_le_bytes([area[2], area[3]]));
    let mut after = area.to_vec();
    match framing {
        Framing::F2 { .. } => {
            let mut bytes = Vec::new();
            let rec = &recs[index];
            leaf::put_record(
                &mut bytes,
                framing,
                Some(oracle),
                None,
                &rec.key,
                &rec.value,
            );
            if heap - (leaf::AREA_HEADER + 2 * count) < bytes.len() + 2 {
                return None;
            }
            let new_heap = heap - bytes.len();
            after[new_heap..heap].copy_from_slice(&bytes);
            let at = leaf::AREA_HEADER + 2 * index;
            let end = leaf::AREA_HEADER + 2 * count;
            after.copy_within(at..end, at + 2);
            after[at..at + 2].copy_from_slice(&(new_heap as u16).to_le_bytes());
            after[0..2].copy_from_slice(&((count + 1) as u16).to_le_bytes());
            after[2..4].copy_from_slice(&(new_heap as u16).to_le_bytes());
            Some(after)
        }
        Framing::Prefix { .. } => {
            // `recs` is the complete page including the new record at `index`; the groups of
            // the before-image are `chunk` records each.
            let predecessor = index.saturating_sub(1);
            let group = predecessor / chunk;
            let first = group * chunk;
            let old_len = chunk.min(recs.len() - 1 - first);
            let encode = |slice: &[Rec]| {
                let mut bytes = vec![slice.len() as u8];
                let mut previous: Option<&[u8]> = None;
                for r in slice {
                    leaf::put_record(
                        &mut bytes,
                        framing,
                        Some(oracle),
                        previous,
                        &r.key,
                        &r.value,
                    );
                    previous = Some(&r.key);
                }
                bytes
            };
            let new_slice = &recs[first..first + old_len + 1];
            // Old extent of the group.
            let at = leaf::AREA_HEADER + 2 * group;
            let old_offset = usize::from(u16::from_le_bytes([area[at], area[at + 1]]));
            let old_bytes = encode(&recs_without(recs, index)[first..first + old_len]);
            let mut pieces: Vec<Vec<u8>> = Vec::new();
            if split {
                let half = new_slice.len() / 2;
                pieces.push(encode(&new_slice[..half]));
                pieces.push(encode(&new_slice[half..]));
            } else {
                pieces.push(encode(new_slice));
            }
            let needed: usize = pieces.iter().map(Vec::len).sum::<usize>() + 2 * (pieces.len() - 1);
            if heap - (leaf::AREA_HEADER + 2 * count) < needed {
                return None;
            }
            after[old_offset..old_offset + old_bytes.len()].fill(0);
            let mut new_heap = heap;
            let mut offsets = Vec::new();
            for piece in &pieces {
                new_heap -= piece.len();
                after[new_heap..new_heap + piece.len()].copy_from_slice(piece);
                offsets.push(new_heap);
            }
            let dir_end = leaf::AREA_HEADER + 2 * count;
            if pieces.len() == 2 {
                after.copy_within(at + 2..dir_end, at + 4);
            }
            for (i, offset) in offsets.iter().enumerate() {
                after[at + 2 * i..at + 2 * i + 2].copy_from_slice(&(*offset as u16).to_le_bytes());
            }
            after[0..2].copy_from_slice(&((count + pieces.len() - 1) as u16).to_le_bytes());
            after[2..4].copy_from_slice(&(new_heap as u16).to_le_bytes());
            Some(after)
        }
        Framing::Current => None,
    }
}

fn recs_without(recs: &[Rec], index: usize) -> Vec<Rec> {
    recs.iter()
        .enumerate()
        .filter(|&(i, _)| i != index)
        .map(|(_, r)| r.clone())
        .collect()
}

fn deltas(datasets: &[Dataset], groups: &[Group], limits: &[usize]) -> BenchResult<()> {
    let data = &datasets[RowKind::R3 as usize];
    let oracle = &data.registry;
    let engine_data = &datasets[RowKind::R2 as usize];
    let mut engine = Delta::default();
    let mut f2 = Delta::default();
    let mut prefixes: Vec<(u8, usize, Delta, Delta)> = [(8u8, 6usize), (16, 12), (32, 24)]
        .into_iter()
        .map(|(limit, chunk)| (limit, chunk, Delta::default(), Delta::default()))
        .collect();
    for (g, &limit) in groups.iter().zip(limits) {
        if g.ns == Ns::Catalog {
            continue;
        }
        // Current format on the engine's own page, real rows (R2).
        let recs = &engine_data.recs[g.range.0..g.range.1];
        let ranges = pack(Framing::Current, &engine_data.registry, recs, limit);
        let step = (ranges.len() / 8).max(1);
        for &(s, e) in ranges.iter().step_by(step).take(8) {
            let page_recs = &recs[s..e];
            for k in 0..page_recs.len() {
                let mut before = SlottedPage::new(PAGE - leaf::AREA_OFFSET).unwrap();
                for (i, r) in page_recs.iter().enumerate() {
                    if i != k {
                        let mut record = (r.key.len() as u16).to_le_bytes().to_vec();
                        record.extend_from_slice(&r.key);
                        record.extend_from_slice(&r.value);
                        before.push(&record).unwrap();
                    }
                }
                let mut record = (page_recs[k].key.len() as u16).to_le_bytes().to_vec();
                record.extend_from_slice(&page_recs[k].key);
                record.extend_from_slice(&page_recs[k].value);
                let mut after = before.clone();
                if after.contiguous_free_space() < record.len() + 4 {
                    engine.add(before.as_bytes(), None);
                    continue;
                }
                after.insert(k, &record).unwrap();
                engine.add(before.as_bytes(), Some(after.as_bytes().to_vec()));
            }
        }
        // 2-byte-slot layouts on R3 rows.
        let recs = &data.recs[g.range.0..g.range.1];
        let ranges = pack(Framing::F2 { derived: false }, oracle, recs, limit);
        let step = (ranges.len() / 8).max(1);
        for &(s, e) in ranges.iter().step_by(step).take(8) {
            let page_recs = &recs[s..e];
            for k in 1..page_recs.len() {
                let others = recs_without(page_recs, k);
                let refs: Vec<(&[u8], &[u8])> = others
                    .iter()
                    .map(|r| (r.key.as_slice(), r.value.as_slice()))
                    .collect();
                let framing = Framing::F2 { derived: false };
                let before = leaf::encode_area(framing, Some(oracle), PAGE, &refs).unwrap();
                f2.add(
                    &before,
                    model_insert(&before, framing, oracle, k, page_recs, 1, false),
                );
                for (group, chunk, rewrite, split) in &mut prefixes {
                    let framing = Framing::Prefix {
                        derived: false,
                        group: *group,
                    };
                    let before = encode_chunked(framing, oracle, &others, *chunk);
                    rewrite.add(
                        &before,
                        model_insert(&before, framing, oracle, k, page_recs, *chunk, false),
                    );
                    split.add(
                        &before,
                        model_insert(&before, framing, oracle, k, page_recs, *chunk, true),
                    );
                }
            }
        }
    }
    engine.report("current engine SlottedPage 4-byte slots R2 rows");
    f2.report("F2 dense 2-byte slots R3 rows");
    for (group, chunk, rewrite, split) in &prefixes {
        rewrite.report(&format!(
            "P{group} insert into a {chunk}-record group: rewrite the group"
        ));
        split.report(&format!(
            "P{group} insert that splits a {chunk}-record group in two"
        ));
    }
    Ok(())
}

fn encode_chunked(
    framing: Framing,
    oracle: &dyn leaf::Oracle,
    recs: &[Rec],
    chunk: usize,
) -> Vec<u8> {
    let area_len = PAGE - leaf::AREA_OFFSET;
    let mut heap = Vec::new();
    let mut dir = Vec::new();
    for group in recs.chunks(chunk) {
        dir.push(heap.len());
        heap.push(group.len() as u8);
        let mut previous: Option<&[u8]> = None;
        for r in group {
            leaf::put_record(&mut heap, framing, Some(oracle), previous, &r.key, &r.value);
            previous = Some(&r.key);
        }
    }
    let heap_start = area_len - heap.len();
    let mut area = vec![0u8; area_len];
    area[0..2].copy_from_slice(&(dir.len() as u16).to_le_bytes());
    area[2..4].copy_from_slice(&(heap_start as u16).to_le_bytes());
    area[4] = framing.layout_byte();
    if let Framing::Prefix { group, .. } = framing {
        area[5] = group;
    }
    for (i, off) in dir.iter().enumerate() {
        let at = leaf::AREA_HEADER + 2 * i;
        area[at..at + 2].copy_from_slice(&((heap_start + off) as u16).to_le_bytes());
    }
    area[heap_start..].copy_from_slice(&heap);
    area
}

/// 16-bit directory offsets against every power-of-two page size from 4 KiB to 128 KiB.
fn page_size_limits(data: &Dataset) {
    let recs: Vec<&Rec> = data
        .recs
        .iter()
        .filter(|r| r.ns == Ns::ByScore)
        .take(20_000)
        .collect();
    for page_size in [4096usize, 8192, 16384, 32768, 65536, 131_072] {
        let framing = Framing::Prefix {
            derived: false,
            group: 16,
        };
        let name = format!("page_{page_size}");
        let area_len = page_size - leaf::AREA_OFFSET;
        let owned: Vec<Rec> = recs.iter().map(|r| (*r).clone()).collect();
        let pages = pack(
            framing,
            &data.registry,
            &owned,
            leaf::capacity(page_size).min(65_535),
        );
        let (s, e) = pages[0];
        let refs: Vec<(&[u8], &[u8])> = owned[s..e]
            .iter()
            .map(|r| (r.key.as_slice(), r.value.as_slice()))
            .collect();
        match leaf::encode_area(framing, Some(&data.registry), page_size, &refs) {
            Ok(area) => {
                let decoded = leaf::decode_area(&area, Some(&data.registry)).unwrap();
                assert_eq!(decoded.len(), e - s);
                let groups = usize::from(u16::from_le_bytes([area[0], area[1]]));
                let max = (0..groups)
                    .map(|i| usize::from(u16::from_le_bytes([area[8 + 2 * i], area[9 + 2 * i]])))
                    .max()
                    .unwrap_or(0);
                emit("limits", &name, "area_bytes", area_len);
                emit("limits", &name, "records_in_first_page", e - s);
                emit("limits", &name, "max_directory_offset", max);
                emit(
                    "limits",
                    &name,
                    "fits_16_bits",
                    max <= usize::from(u16::MAX),
                );
            }
            Err(error) => {
                emit("limits", &name, "area_bytes", area_len);
                emit("limits", &name, "refused", error.replace(',', ";"));
            }
        }
    }
}
