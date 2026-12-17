import sys
p = sys.argv[1]
s = open(p, encoding='utf-8').read()
old = '                "mixed" => (n.div_ceil(2), (n / 2).max(1)),\n'
assert s.count(old) == 1
s = s.replace(old, old + '                "writeheavy" => (n.div_ceil(4), (n - n.div_ceil(4)).max(1)),\n')
old = '            if checkpoint_each {\n                db.checkpoint()?;\n            }\n'
assert s.count(old) == 1, 'ckpt'
s = s.replace(old, '            if checkpoint_each {\n                let t0 = Instant::now();\n                db.checkpoint()?;\n                println!("# checkpoint {mix} {n} ms={:.1}", t0.elapsed().as_secs_f64() * 1e3);\n            }\n')
old = '//! - `mixed`: half the workers read, half write.\n'
assert s.count(old) == 1
s = s.replace(old, old + '//! - `writeheavy`: a quarter of the workers (at least one) read, the rest write.\n')
open(p, 'w', encoding='utf-8', newline='\n').write(s)
