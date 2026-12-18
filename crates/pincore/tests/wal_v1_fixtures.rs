// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Databases written by a build that predates WAL v2 open, recover and keep working.

use std::{
    collections::BTreeMap,
    fs,
    ops::Bound::Unbounded,
    path::{Path, PathBuf},
};

use pincore::{
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
    wal_tree::WalTree,
    wal_v2::WalFormat,
};

const START: WalStart = WalStart {
    identity: WalIdentity {
        database_id: [0x5a; 16],
        epoch: 3,
    },
    position: WalPosition {
        first_lsn: 5,
        commit_sequence: 2,
    },
};
const FILES: [&str; 4] = ["db.tree", "db.wal", "db.wal.alternate", "db.wal.boundary"];

fn expected() -> BTreeMap<Vec<u8>, Vec<u8>> {
    let mut model = BTreeMap::new();
    for key in 0..24u8 {
        model.insert(vec![b'k', key], vec![key; 250]);
    }
    for key in 0..6u8 {
        model.insert(vec![b'k', key], vec![0xee; 1800]);
    }
    for key in 18..21u8 {
        model.remove(&vec![b'k', key]);
    }
    model.insert(b"kz".to_vec(), vec![4; 40]);
    model
}

fn copy(name: &str) -> PathBuf {
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/wal-v1")
        .join(name);
    let target =
        std::env::temp_dir().join(format!("pindb-v1-fixture-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&target);
    fs::create_dir_all(&target).unwrap();
    for file in FILES {
        fs::copy(source.join(file), target.join(file)).unwrap();
    }
    target
}

fn contents(tree: &WalTree) -> BTreeMap<Vec<u8>, Vec<u8>> {
    tree.range(Unbounded, Unbounded)
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

fn open(dir: &Path) -> WalTree {
    WalTree::open(dir.join("db.tree"), dir.join("db.wal"), 64, START).unwrap()
}

#[test]
fn v1_fixtures_recover_and_continue_with_wal_v2() {
    for name in ["plain", "pnwd"] {
        let dir = copy(name);
        let mut model = expected();
        let mut tree = open(&dir);
        assert_eq!(contents(&tree), model, "{name}: recovered contents");
        tree.validate().unwrap();

        // Continue in the same generation with WAL v2, then rotate into a v2 generation.
        tree.set_wal_format(WalFormat::V2_DEFAULT).unwrap();
        for revision in 0..4u8 {
            tree.insert(100 + u64::from(revision), b"kz", &[revision + 10; 40])
                .unwrap();
        }
        model.insert(b"kz".to_vec(), vec![13; 40]);
        tree.rotate_wal().unwrap().unwrap();
        tree.insert(200, b"new", b"after rotation").unwrap();
        model.insert(b"new".to_vec(), b"after rotation".to_vec());
        drop(tree);

        let tree = open(&dir);
        assert_eq!(contents(&tree), model, "{name}: after v2 writes");
        tree.validate().unwrap();
        drop(tree);
        fs::remove_dir_all(&dir).unwrap();
    }
}

#[test]
fn v1_fixtures_are_unchanged() {
    // Guard against accidental regeneration: the sizes the pre-v2 build produced.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/wal-v1");
    for (name, wal) in [("plain", 281_076), ("pnwd", 119_247)] {
        assert_eq!(
            fs::metadata(root.join(name).join("db.wal")).unwrap().len(),
            wal
        );
        assert_eq!(
            fs::metadata(root.join(name).join("db.tree")).unwrap().len(),
            40_960
        );
    }
}
