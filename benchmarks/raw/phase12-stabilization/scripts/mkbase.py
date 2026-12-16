# Builds baseline source trees: git archive of REV plus the current pinprofile harness overlay.
import io, subprocess, sys, tarfile, pathlib, re
repo, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
for rev in sys.argv[3:]:
    dst = out / f"base-{rev}"
    if not dst.exists():
        data = subprocess.run(["git", "-C", str(repo), "archive", rev], check=True, capture_output=True).stdout
        tarfile.open(fileobj=io.BytesIO(data)).extractall(dst)
    src = repo / "crates/pinprofile/src"
    tgt = dst / "crates/pinprofile/src"
    for name in ["alloc.rs", "results.rs", "workers.rs"]:
        (tgt / name).write_bytes((src / name).read_bytes())
    (tgt / "cache_cfg.rs").write_text('''// Baseline build: no result-chunk cache.
use pincore::relational::RelationalDatabase;
use pinsql::Session;
pub fn session(db: &RelationalDatabase) -> Session<'_> { Session::new(db) }
pub fn retained() -> usize { 0 }
''', newline="\n")
    main = (tgt / "main.rs").read_text(encoding="utf-8")
    for mod in ["cache_cfg", "results", "workers"]:
        if f"mod {mod};" not in main:
            main = main.replace("mod alloc;\n", f"mod alloc;\nmod {mod};\n", 1)
    if '"workers" =>' not in main:
        main = re.sub(r'(\n\s*)("rows" => rows::run\(&scratch\),)', r'\1"workers" => workers::run(&scratch),\1\2', main, 1)
    if '"results" =>' not in main:
        main = re.sub(r'(\n\s*)("rows" => rows::run\(&scratch\),)', r'\1"results" => results::run(&scratch),\1\2', main, 1)
    (tgt / "main.rs").write_text(main, encoding="utf-8", newline="\n")
    print("prepared", dst)
