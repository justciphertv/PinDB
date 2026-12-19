//! Diagnostic only: shared file-object positional I/O vs independently opened readers.
//! The fixture has no lock; this comparison does not authorize new engine handles.
use std::{env, fs::File, io::{self, BufWriter, Read, Write}, path::Path, sync::Barrier, thread, time::Instant};

const PAGE: usize = 8192;
const PAGES: usize = 32768;
const OPS_PER_WORKER: usize = 4096;

#[cfg(windows)]
fn read_at(file: &File, bytes: &mut [u8], off: u64) -> io::Result<usize> {
    use std::os::windows::fs::FileExt;
    file.seek_read(bytes, off)
}
#[cfg(unix)]
fn read_at(file: &File, bytes: &mut [u8], off: u64) -> io::Result<usize> {
    use std::os::unix::fs::FileExt;
    file.read_at(bytes, off)
}

fn trial(path: &Path, dup: bool, workers: usize) -> io::Result<(f64, [u128; 4])> {
    let owner = File::open(path)?;
    let handles: Vec<File> = (0..workers).map(|_| if dup { owner.try_clone() } else { File::open(path) }).collect::<io::Result<_>>()?;
    let ready = Barrier::new(workers + 1);
    let (elapsed, mut samples) = thread::scope(|scope| {
        let threads: Vec<_> = handles.into_iter().enumerate().map(|(i, file)| {
            let ready = &ready;
            scope.spawn(move || -> io::Result<Vec<u128>> {
                let mut samples = Vec::with_capacity(OPS_PER_WORKER);
                let mut state = (i as u64 * 7919 + 1) | 1;
                let mut page = [0; PAGE];
                ready.wait();
                for _ in 0..OPS_PER_WORKER {
                    state ^= state >> 12;
                    state ^= state << 25;
                    state ^= state >> 27;
                    let slot = state.wrapping_mul(0x2545_f491_4f6c_dd1d) % PAGES as u64;
                    let started = Instant::now();
                    let count = read_at(&file, &mut page, slot * PAGE as u64)?;
                    samples.push(started.elapsed().as_nanos());
                    assert_eq!(count, PAGE);
                    assert_eq!(page[..8], slot.to_le_bytes());
                }
                Ok(samples)
            })
        }).collect();
        let started = Instant::now();
        ready.wait();
        let mut times = Vec::with_capacity(workers * OPS_PER_WORKER);
        for handle in threads { times.extend(handle.join().expect("reader panicked")?); }
        Ok::<_, io::Error>((started.elapsed().as_secs_f64(), times))
    })?;
    samples.sort_unstable();
    let select = |p: usize| samples[(samples.len() * p).div_ceil(1000) - 1];
    Ok((samples.len() as f64 / elapsed, [select(500), select(950), select(990), select(999)]))
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).expect("argument: new scratch fixture file");
    let path = Path::new(&path);
    let file = File::options().write(true).create_new(true).open(path)?;
    let mut out = BufWriter::new(file);
    let mut page = [0x5a; PAGE];
    for slot in 0..PAGES as u64 {
        page[..8].copy_from_slice(&slot.to_le_bytes());
        out.write_all(&page)?;
    }
    out.flush()?;
    drop(out);
    let mut cached = File::open(path)?;
    for _ in 0..PAGES { cached.read_exact(&mut page)?; }
    drop(cached);
    println!("round,workers,handles,ops,ops_per_s,p50_ns,p95_ns,p99_ns,p999_ns");
    for workers in [1, 4, 16, 64] {
        for (round, order) in [[true, false], [false, true], [true, false]].into_iter().enumerate() {
            for dup in order {
                let (rate, [p50, p95, p99, p999]) = trial(path, dup, workers)?;
                let tag = if dup { "duplicate" } else { "separate_open" };
                println!("{},{workers},{tag},{},{rate:.1},{p50},{p95},{p99},{p999}", round + 1, workers * OPS_PER_WORKER);
            }
        }
    }
    std::fs::remove_file(path)
}
