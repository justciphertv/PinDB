// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! The acknowledgment ledger: an append-only record, kept off the device under test, of which
//! transactions were about to commit (`I writer seq`) and which commits returned success
//! (`A writer seq`). Each line is durable (file `sync_data`, or the server's reply) before the
//! harness proceeds, so after any failure the ledger is a lower bound on acknowledged work and an
//! upper bound on attempted work.
//!
//! Two sinks: a local file (put it on a different physical device, or a network share), or a
//! `ledger-server` on another machine reached over TCP. Only the TCP form survives a power cut
//! of the whole test machine; see `docs/PHYSICAL_DURABILITY_TESTING.md`.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::Mutex;

use crate::Fallible;

pub enum Sink {
    File(Mutex<File>),
    Tcp(Mutex<(TcpStream, BufReader<TcpStream>)>),
}

impl Sink {
    pub fn file(path: &Path) -> Fallible<Self> {
        let file = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self::File(Mutex::new(file)))
    }

    pub fn tcp(address: &str) -> Fallible<Self> {
        let stream = TcpStream::connect(address)?;
        stream.set_nodelay(true)?;
        let reader = BufReader::new(stream.try_clone()?);
        Ok(Self::Tcp(Mutex::new((stream, reader))))
    }

    /// Appends one record and returns only once it is durable.
    pub fn record(&self, kind: char, writer: u32, seq: u64) -> Fallible<()> {
        let line = format!("{kind} {writer} {seq}\n");
        match self {
            Self::File(file) => {
                let mut file = file.lock().map_err(|_| "ledger lock poisoned")?;
                file.write_all(line.as_bytes())?;
                file.sync_data()?;
            }
            Self::Tcp(conn) => {
                let mut conn = conn.lock().map_err(|_| "ledger lock poisoned")?;
                conn.0.write_all(line.as_bytes())?;
                let mut reply = String::new();
                conn.1.read_line(&mut reply)?;
                if reply != "ok\n" {
                    return Err(format!("ledger server replied {reply:?}").into());
                }
            }
        }
        Ok(())
    }
}

/// Per-writer high-water marks read back from a ledger.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Marks {
    /// Highest sequence whose commit returned success.
    pub acked: u64,
    /// Highest sequence that was about to commit.
    pub intended: u64,
}

/// Parses a ledger. A final line without a newline (torn by a crash of the ledger's own machine)
/// is ignored; any other malformed line is an error.
pub fn read(path: &Path) -> Fallible<BTreeMap<u32, Marks>> {
    let mut text = String::new();
    File::open(path)?.read_to_string(&mut text)?;
    let complete = match text.rfind('\n') {
        Some(end) => &text[..=end],
        None => "",
    };
    let mut marks: BTreeMap<u32, Marks> = BTreeMap::new();
    for (number, line) in complete.lines().enumerate() {
        let mut fields = line.split(' ');
        let (Some(kind), Some(writer), Some(seq), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(format!("ledger line {}: {line:?}", number + 1).into());
        };
        let writer: u32 = writer.parse()?;
        let seq: u64 = seq.parse()?;
        let entry = marks.entry(writer).or_default();
        match kind {
            "I" => entry.intended = entry.intended.max(seq),
            "A" => entry.acked = entry.acked.max(seq),
            _ => return Err(format!("ledger line {}: kind {kind:?}", number + 1).into()),
        }
    }
    for (writer, mark) in &marks {
        if mark.acked > mark.intended {
            return Err(format!(
                "ledger: writer {writer} acked {} > intended {}",
                mark.acked, mark.intended
            )
            .into());
        }
    }
    Ok(marks)
}

/// Accepts harness connections and appends each received line to `path` with `sync_data`
/// before replying `ok`. Serves one connection at a time, forever.
pub fn serve(listen: &str, path: &Path) -> Fallible<()> {
    let listener = TcpListener::bind(listen)?;
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    eprintln!(
        "ledger-server listening on {listen}, appending to {}",
        path.display()
    );
    for stream in listener.incoming() {
        let stream = stream?;
        stream.set_nodelay(true)?;
        let peer = stream.peer_addr()?;
        eprintln!("connection from {peer}");
        let mut writer = stream.try_clone()?;
        for line in BufReader::new(stream).lines() {
            let Ok(line) = line else { break };
            file.write_all(line.as_bytes())?;
            file.write_all(b"\n")?;
            file.sync_data()?;
            if writer.write_all(b"ok\n").is_err() {
                break;
            }
        }
        eprintln!("connection from {peer} closed");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> Fallible<BTreeMap<u32, Marks>> {
        let dir = std::env::temp_dir().join(format!("pinpower-ledger-{}", std::process::id()));
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(format!("{}.txt", text.len()));
        std::fs::write(&path, text)?;
        let out = read(&path);
        let _ = std::fs::remove_file(&path);
        out
    }

    #[test]
    fn marks_take_the_highest_sequence_and_ignore_a_torn_tail() {
        let marks = parse("I 0 1\nA 0 1\nI 0 2\nI 1 1\nA 0 2\nI 0 3\nA 0 3").unwrap();
        assert_eq!(
            marks[&0],
            Marks {
                acked: 2,
                intended: 3
            }
        );
        assert_eq!(
            marks[&1],
            Marks {
                acked: 0,
                intended: 1
            }
        );
    }

    #[test]
    fn malformed_or_inconsistent_ledgers_are_rejected() {
        assert!(parse("X 0 1\n").is_err());
        assert!(parse("A 0\n").is_err());
        assert!(parse("A 0 2\nI 0 1\n").is_err());
    }
}
