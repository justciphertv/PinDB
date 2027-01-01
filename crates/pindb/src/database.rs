// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{SystemTime, UNIX_EPOCH},
};

use pincore::{
    database::Database as Storage,
    relational::RelationalDatabase,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
    wal_tree::{WalTreeError, recorded_start},
};
use pinsql::Limits;

use crate::{Connection, Error, ErrorKind, OpenOptions, Result};

/// An open database. Cheap to clone, and `Send + Sync`: every clone and every
/// [`Connection`] shares one set of files and one cache.
///
/// The files stay open while any clone or connection is alive. [`Database::close`] closes
/// them and reports whether the final checkpoint worked; dropping the last handle closes them
/// the same way but cannot report an error. Either way every committed transaction is durable.
#[derive(Clone)]
pub struct Database {
    inner: Arc<Inner>,
}

pub(crate) struct Inner {
    db: Option<RelationalDatabase>,
    path: PathBuf,
    limits: Limits,
    /// A directory [`Database::temporary`] made, removed after the files close.
    temporary: Option<PathBuf>,
}

/// Counters for one open database.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub struct Stats {
    /// The sequence number of the last committed write transaction.
    pub commit_sequence: u64,
    /// Read snapshots open now.
    pub active_readers: usize,
    /// Write transactions open now.
    pub active_writers: usize,
    /// Checkpoints, automatic and explicit, since the database opened.
    pub checkpoints: u64,
    /// Bytes in the write-ahead log now.
    pub wal_bytes: u64,
}

impl Database {
    /// Opens the database at `path`, creating it if it is missing, with default options.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with(path, &OpenOptions::new())
    }

    /// Opens or creates the database at `path` with `options`.
    pub fn open_with(path: impl AsRef<Path>, options: &OpenOptions) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let db = open_files(&path, options)?;
        Ok(Self {
            inner: Arc::new(Inner {
                db: Some(db),
                path,
                limits: options.limits,
                temporary: None,
            }),
        })
    }

    /// A new database in a new directory under the system's temporary directory. The directory
    /// and every file in it are removed when the database closes. Useful for tests and scratch
    /// work; PinDB has no database held only in memory.
    pub fn temporary() -> Result<Self> {
        Self::temporary_with(&OpenOptions::new())
    }

    /// [`Database::temporary`] with `options`; `create` and `create_new` are ignored.
    pub fn temporary_with(options: &OpenOptions) -> Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos());
        let directory = std::env::temp_dir().join(format!(
            "pindb-{}-{nanos}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&directory)?;
        let path = directory.join("temporary.pindb");
        let options = options.clone().create(true).create_new(true);
        match open_files(&path, &options) {
            Ok(db) => Ok(Self {
                inner: Arc::new(Inner {
                    db: Some(db),
                    path,
                    limits: options.limits,
                    temporary: Some(directory),
                }),
            }),
            Err(error) => {
                let _ = fs::remove_dir_all(&directory);
                Err(error)
            }
        }
    }

    /// A new connection. Each connection runs one statement at a time; use one per thread.
    pub fn connect(&self) -> Result<Connection> {
        Ok(Connection::new(Arc::clone(&self.inner)))
    }

    /// Writes the pages recorded in the log into the main file, so the next open replays less.
    /// PinDB also checkpoints on its own as the log grows, and when it closes.
    pub fn checkpoint(&self) -> Result<()> {
        self.inner.db().checkpoint()?;
        Ok(())
    }

    /// Counters since the database opened.
    pub fn stats(&self) -> Result<Stats> {
        let stats = self.inner.db().stats()?;
        Ok(Stats {
            commit_sequence: stats.commit_sequence,
            active_readers: stats.active_readers,
            active_writers: stats.active_writers,
            checkpoints: stats.checkpoint.automatic + stats.checkpoint.manual,
            wal_bytes: stats.checkpoint.wal_bytes,
        })
    }

    /// The path the database was opened at.
    pub fn path(&self) -> &Path {
        &self.inner.path
    }

    /// Closes the files after a final checkpoint, and reports whether it worked.
    ///
    /// Fails with [`ErrorKind::Busy`] and closes nothing while another clone of this handle or
    /// any [`Connection`] is alive; drop them first.
    pub fn close(self) -> Result<()> {
        let mut inner = Arc::try_unwrap(self.inner).map_err(|_| {
            Error::new(
                ErrorKind::Busy,
                "database still has open connections or other handles",
            )
        })?;
        let db = inner.db.take().expect("an open database");
        // `inner` drops after the shutdown, removing a temporary directory.
        db.shutdown()?;
        Ok(())
    }
}

impl std::fmt::Debug for Database {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Database")
            .field("path", &self.inner.path)
            .finish_non_exhaustive()
    }
}

impl Inner {
    pub(crate) fn db(&self) -> &RelationalDatabase {
        self.db.as_ref().expect("an open database")
    }

    pub(crate) fn limits(&self) -> Limits {
        self.limits
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        if let Some(db) = self.db.take() {
            // Every committed transaction is already durable; a failed final checkpoint only
            // means the next open replays more.
            let _ = db.shutdown();
        }
        if let Some(directory) = &self.temporary {
            let _ = fs::remove_dir_all(directory);
        }
    }
}

/// `<path>-wal`: the log beside the tree file.
fn wal_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push("-wal");
    PathBuf::from(name)
}

fn open_files(path: &Path, options: &OpenOptions) -> Result<RelationalDatabase> {
    let max_pages = options.max_pages()?;
    let config = options.transaction_config()?;
    let wal = wal_path(path);
    let exists = match fs::symlink_metadata(path) {
        Ok(_) => true,
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(error) => return Err(error.into()),
    };
    if exists && options.create_new {
        return Err(Error::from(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("{} already exists", path.display()),
        )));
    }
    if !exists {
        if !options.create {
            return Err(Error::new(
                ErrorKind::NotFound,
                format!("no database at {}", path.display()),
            ));
        }
        return Ok(RelationalDatabase::create(
            path,
            &wal,
            max_pages,
            new_start()?,
            config,
        )?);
    }
    let start = recorded_start(path).map_err(|error| opening(path, error))?;
    let opened = if options.strict_recovery {
        Storage::open_strict(path, &wal, max_pages, start, config)
            .map_err(Error::from)
            .and_then(|storage| Ok(RelationalDatabase::from_storage(storage, start, config)?))
    } else {
        // Also finishes a create that a crash interrupted before its catalog was written.
        RelationalDatabase::open_completing_bootstrap(path, &wal, max_pages, start, config)
            .map_err(Error::from)
    };
    opened.map_err(|error| too_large(error, options))
}

/// A random identity for a new database, at the first log position.
fn new_start() -> Result<WalStart> {
    let mut database_id = [0; 16];
    loop {
        getrandom::fill(&mut database_id)
            .map_err(|error| Error::from(io::Error::other(error.to_string())))?;
        if database_id != [0; 16] {
            break;
        }
    }
    Ok(WalStart {
        identity: WalIdentity {
            database_id,
            epoch: 1,
        },
        position: WalPosition {
            first_lsn: 1,
            commit_sequence: 1,
        },
    })
}

fn opening(path: &Path, error: WalTreeError) -> Error {
    let error = Error::from(error);
    let message = match error.kind() {
        ErrorKind::Busy => format!("{} is open in another process or handle", path.display()),
        ErrorKind::Corruption | ErrorKind::LimitExceeded => {
            format!("{} is not a PinDB database or is damaged", path.display())
        }
        _ => return error,
    };
    error.with_message(message)
}

fn too_large(error: Error, options: &OpenOptions) -> Error {
    if error.kind() == ErrorKind::LimitExceeded {
        let limit = options.max_size_bytes;
        return error.with_message(format!(
            "the database file is larger than max_size_bytes ({limit}); raise it to open"
        ));
    }
    error
}
