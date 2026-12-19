//! Compare correctness of duplicate and separately opened handles under the existing lock.
//! Uses only a fresh diagnostic scratch file, not a database.
use std::{env, fs::File, io::{self, Write}};

#[cfg(windows)]
fn read_at(file: &File, bytes: &mut [u8]) -> io::Result<usize> {
    std::os::windows::fs::FileExt::seek_read(file, bytes, 0)
}
#[cfg(unix)]
fn read_at(file: &File, bytes: &mut [u8]) -> io::Result<usize> {
    std::os::unix::fs::FileExt::read_at(file, bytes, 0)
}

fn main() -> io::Result<()> {
    let path = env::args_os().nth(1).expect("new scratch file path");
    let mut owner = File::options().read(true).write(true).create_new(true).open(&path)?;
    owner.write_all(b"page")?;
    owner.try_lock()?;
    let copy = owner.try_clone()?;
    let separate = File::options().read(true).write(true).open(&path)?;
    let mut bytes = [0; 4];
    assert_eq!(read_at(&copy, &mut bytes)?, 4);
    assert_eq!(&bytes, b"page");
    let check = separate.try_lock();
    println!("independent try_lock while owner locked: {check:?}");
    assert!(matches!(check, Err(std::fs::TryLockError::WouldBlock)));
    let read = read_at(&separate, &mut bytes);
    println!("independent positioned read while owner locked: {read:?}");
    #[cfg(windows)]
    assert_eq!(read.unwrap_err().raw_os_error(), Some(33)); // ERROR_LOCK_VIOLATION
    #[cfg(unix)]
    assert_eq!(read?, 4);
    owner.unlock()?;
    assert_eq!(read_at(&separate, &mut bytes)?, 4);
    assert_eq!(&bytes, b"page");
    println!("owner clone reads under lock; separate handle reads after unlock");
    drop((owner, copy, separate));
    std::fs::remove_file(path)
}
