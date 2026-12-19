import csv, sys, collections
rows = list(csv.DictReader(open('summary.csv')))
V = {(r['workload'], r['keyfmt'], r['wal'], r['kind'], r['name']): float(r['median']) for r in rows}
def g(w, kf, wal, kind, name): return V.get((w, str(kf), str(wal), kind, name), 0.0)
GROUPS = [
 ("SQL parse", ["sql_parse"]), ("SQL bind/plan", ["sql_bind_plan"]),
 ("SQL validate+eval+savepoint", ["sql_validate","sql_eval_rows","sql_savepoint"]),
 ("constraint eval", ["constraints"]), ("dup/unique probes", ["dup_check"]),
 ("row encode", ["row_encode"]), ("key+index entry gen", ["key_encode","index_entries"]),
 ("overlay bookkeeping", ["overlay"]),
 ("commit select+batch+fork+prep", ["commit_select","commit_batch","stage_fork","stage_prepare","frame_collect"]),
 ("tree: descent", ["tree_descend"]), ("tree: take node for edit", ["tree_own"]),
 ("tree: leaf slot edit + buffer put", ["tree_edit"]),
 ("tree: split/redistribute/other + page reads/allocs", ["tree_mutate","base_read","page_alloc"]),
 ("encode+CRC", ["encode_crc"]), ("WAL frame build", ["wal_frame"]),
 ("history reserve+capture", ["hist_reserve","hist_capture"]),
 ("WAL write", ["wal_write"]), ("WAL sync", ["wal_sync"]), ("journal", ["journal"]),
 ("pub: tree-file writes", ["pub_tree_write"]),
 ("pub: pool/cache inval+admit", ["pub_gate","pub_invalidate","pub_admit"]),
 ("pub: history+pins", ["pub_history","pub_pins"]), ("commit tail", ["commit_tail"]),
]
def table(w, kf, wal):
    tot = g(w,kf,wal,'scalar','wall_us_row'); out=[]
    attributed=0
    for label, names in GROUPS:
        us = sum(g(w,kf,wal,'phase_us',n) for n in names)
        al = sum(g(w,kf,wal,'phase_allocs',n) for n in names)
        attributed += us
        out.append((label, us, al))
    out.append(("unattributed (timer overhead, API glue)", tot-attributed, g(w,kf,wal,'scalar','allocs_row')-sum(o[2] for o in out)))
    return tot, out
W = sys.argv[1:] or ['native_indexed','sql_prepared_indexed','sql_unprepared_indexed','sql_prepared_plain','native_plain','update_indexed']
for kf,wal in [(2,1)]:
    for w in W:
        tot,out = table(w,kf,wal)
        print(f"\n### {w} kf{kf} wal{wal}: wall {tot:.2f} us/row, allocs {g(w,kf,wal,'scalar','allocs_row'):.1f}/row, WAL {g(w,kf,wal,'scalar','wal_bytes_commit'):.0f} B/commit")
        for l,us,al in out:
            if abs(us)>0.005 or abs(al)>0.05: print(f"| {l} | {us:.2f} | {us/tot*100:.1f}% | {al:.2f} |")
