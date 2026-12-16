// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Result-chunk cache configuration for the profiling modes. This file is the only one that
//! differs when the harness is compiled against builds without the cache (it then returns
//! `Session::new` and zero), so one harness source measures every layout.

use std::env;

use pincore::relational::RelationalDatabase;
use pinsql::{Limits, Session};

/// A session with the cache configured by `PINPROFILE_CACHE`: `off` disables it, anything else
/// keeps the defaults.
pub fn session(db: &RelationalDatabase) -> Session<'_> {
    if env::var("PINPROFILE_CACHE").is_ok_and(|v| v == "off") {
        Session::with_limits(
            db,
            Limits {
                result_cache_thread_bytes: 0,
                result_cache_process_bytes: 0,
                ..Limits::DEFAULT
            },
        )
    } else {
        Session::new(db)
    }
}

/// Process-wide bytes retained by result-chunk caches.
pub fn retained() -> usize {
    pinsql::exec::result_cache_retained_bytes()
}
