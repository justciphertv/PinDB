// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! UNIQUE, CHECK and FOREIGN KEY constraints through the relational transaction API.

use super::*;
use crate::{
    database::{DatabaseError, TransactionConfig},
    file_pages::tests::TempFile,
    wal::WalIdentity,
    wal_file::{WalPosition, WalStart},
};

struct Files {
    tree: TempFile,
    wal: TempFile,
    start: WalStart,
}

fn files() -> Files {
    let tree = TempFile::new();
    let mut wal = TempFile::new();
    wal.track_extra(wal.path.with_file_name("pages.pin.boundary"));
    wal.track_extra(wal.path.with_file_name("pages.pin.alternate"));
    Files {
        tree,
        wal,
        start: WalStart {
            identity: WalIdentity {
                database_id: [29; 16],
                epoch: 1,
            },
            position: WalPosition {
                first_lsn: 1,
                commit_sequence: 1,
            },
        },
    }
}

fn create(files: &Files) -> RelationalDatabase {
    RelationalDatabase::create(
        &files.tree.path,
        &files.wal.path,
        4096,
        files.start,
        TransactionConfig::default(),
    )
    .unwrap()
}

fn open(files: &Files) -> RelationalDatabase {
    RelationalDatabase::open(
        &files.tree.path,
        &files.wal.path,
        4096,
        files.start,
        TransactionConfig::default(),
    )
    .unwrap()
}

fn refs(values: &[Value]) -> Vec<ValueRef<'_>> {
    values.iter().map(Value::as_ref).collect()
}

fn col(position: usize) -> Box<CheckExpr> {
    Box::new(CheckExpr::Column(position))
}

fn int(value: i64) -> Box<CheckExpr> {
    Box::new(CheckExpr::Literal(Value::Int64(value)))
}

fn conflict<T: std::fmt::Debug>(result: Result<T>) -> bool {
    matches!(result, Err(Error::Storage(DatabaseError::Conflict)))
}

/// parents(id BIGINT PRIMARY KEY, name TEXT)
fn parents() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("name", DataType::Text),
        ],
        vec![0],
    )
    .unwrap()
}

/// children(id BIGINT PRIMARY KEY, parent BIGINT NULL, qty BIGINT, code TEXT NULL)
fn children() -> TableDefinition {
    TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("parent", DataType::Int64).nullable(),
            Column::new("qty", DataType::Int64),
            Column::new("code", DataType::Text).nullable(),
        ],
        vec![0],
    )
    .unwrap()
}

fn fk(name: &str, parent_table: &str) -> ForeignKeyDefinition {
    ForeignKeyDefinition {
        name: name.into(),
        columns: vec![1],
        parent_schema: "public".into(),
        parent_table: parent_table.into(),
        on_delete: ReferentialAction::NoAction,
        on_update: ReferentialAction::Restrict,
    }
}

/// parents, and children with `qty > 0`, UNIQUE(code) and a foreign key to parents.
fn setup(db: &RelationalDatabase) {
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "parents", parents()).unwrap();
    tx.create_table_with(
        "public",
        "children",
        children(),
        TableConstraints::new()
            .unique("children_code_key", vec![3])
            .check(
                "positive_qty",
                CheckExpr::Binary(CheckOp::Gt, col(2), int(0)),
            )
            .foreign_key(fk("children_parent_fkey", "parents")),
    )
    .unwrap();
    tx.commit().unwrap();
}

fn parent(id: i64) -> Vec<Value> {
    vec![Value::Int64(id), Value::Text(format!("p{id}"))]
}

fn child(id: i64, parent: Option<i64>, qty: i64, code: Option<&str>) -> Vec<Value> {
    vec![
        Value::Int64(id),
        parent.map_or(Value::Null, Value::Int64),
        Value::Int64(qty),
        code.map_or(Value::Null, |c| Value::Text(c.into())),
    ]
}

fn write(db: &RelationalDatabase, table: &str, row: &[Value]) -> Result<()> {
    let mut tx = db.begin_write()?;
    tx.open_table("public", table)?.insert(&refs(row))?;
    tx.commit()?;
    Ok(())
}

fn delete(db: &RelationalDatabase, table: &str, id: i64) -> Result<bool> {
    let mut tx = db.begin_write()?;
    let deleted = tx
        .open_table("public", table)?
        .delete(&[ValueRef::Int64(id)])?;
    tx.commit()?;
    Ok(deleted)
}

#[test]
fn check_constraints_reject_false_and_accept_null() {
    let files = files();
    let db = create(&files);
    setup(&db);
    write(&db, "parents", &parent(1)).unwrap();
    write(&db, "children", &child(1, Some(1), 5, None)).unwrap();
    assert!(matches!(
        write(&db, "children", &child(2, Some(1), 0, None)),
        Err(Error::CheckViolation(name)) if name == "positive_qty"
    ));
    // Updates are checked too.
    let mut tx = db.begin_write().unwrap();
    let mut table = tx.open_table("public", "children").unwrap();
    assert!(matches!(
        table.update(&[ValueRef::Int64(1)], &refs(&child(1, Some(1), -1, None))),
        Err(Error::CheckViolation(_))
    ));
    table
        .update(&[ValueRef::Int64(1)], &refs(&child(1, Some(1), 9, None)))
        .unwrap();
    // A batch is rejected as a whole.
    assert!(matches!(
        table.insert_batch([
            refs(&child(3, None, 1, None)).as_slice(),
            refs(&child(4, None, -2, None)).as_slice(),
        ]),
        Err(Error::CheckViolation(_))
    ));
    drop(table);
    tx.commit().unwrap();

    // NULL passes; arithmetic errors fail the statement.
    let definition = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("a", DataType::Int32).nullable(),
            Column::new("b", DataType::Int32).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    let ratio = CheckExpr::Binary(
        CheckOp::Lt,
        Box::new(CheckExpr::Binary(CheckOp::Div, col(1), col(2))),
        Box::new(CheckExpr::Literal(Value::Int32(10))),
    );
    let mut tx = db.begin_write().unwrap();
    tx.create_table_with(
        "public",
        "ratios",
        definition,
        TableConstraints::new().check("small_ratio", ratio),
    )
    .unwrap();
    tx.commit().unwrap();
    let ratio_row = |a: Option<i32>, b: Option<i32>| {
        vec![
            Value::Int64(1),
            a.map_or(Value::Null, Value::Int32),
            b.map_or(Value::Null, Value::Int32),
        ]
    };
    let attempt = |row: Vec<Value>| -> Result<()> {
        let mut tx = db.begin_write()?;
        tx.open_table("public", "ratios")?.upsert(&refs(&row))?;
        tx.commit()?;
        Ok(())
    };
    attempt(ratio_row(None, Some(2))).unwrap();
    attempt(ratio_row(Some(9), Some(1))).unwrap();
    assert!(matches!(
        attempt(ratio_row(Some(90), Some(1))),
        Err(Error::CheckViolation(_))
    ));
    assert!(matches!(
        attempt(ratio_row(Some(1), Some(0))),
        Err(Error::DivisionByZero)
    ));
    db.shutdown().unwrap();
}

#[test]
fn unique_constraints_are_indexes_that_cannot_be_dropped() {
    let files = files();
    let db = create(&files);
    setup(&db);
    write(&db, "children", &child(1, None, 1, Some("a"))).unwrap();
    write(&db, "children", &child(2, None, 1, None)).unwrap();
    write(&db, "children", &child(3, None, 1, None)).unwrap();
    assert!(matches!(
        write(&db, "children", &child(4, None, 1, Some("a"))),
        Err(Error::UniqueViolation(name)) if name == "children_code_key"
    ));
    let mut tx = db.begin_write().unwrap();
    assert!(matches!(
        tx.drop_index("public", "children_code_key"),
        Err(Error::InvalidDefinition(_))
    ));
    assert!(matches!(
        tx.drop_index("public", "children_parent_fkey"),
        Err(Error::InvalidDefinition(_))
    ));
    let read = db.begin_read().unwrap();
    let table = read.open_table("public", "children").unwrap();
    let definition = table.definition();
    assert!(
        definition
            .index("children_code_key")
            .unwrap()
            .is_constraint()
    );
    assert!(definition.index("children_code_key").unwrap().is_unique());
    assert_eq!(definition.checks()[0].name(), "positive_qty");
    assert_eq!(definition.foreign_keys()[0].columns(), &[1]);
    drop(table);
    drop(read);
    drop(tx);
    db.shutdown().unwrap();
}

#[test]
fn foreign_keys_enforce_both_sides() {
    let files = files();
    let db = create(&files);
    setup(&db);
    write(&db, "parents", &parent(1)).unwrap();
    write(&db, "parents", &parent(2)).unwrap();
    // Child side: the referenced row must exist; NULL references nothing.
    write(&db, "children", &child(1, Some(1), 1, None)).unwrap();
    write(&db, "children", &child(2, None, 1, None)).unwrap();
    assert!(matches!(
        write(&db, "children", &child(3, Some(9), 1, None)),
        Err(Error::ForeignKeyViolation(name)) if name == "children_parent_fkey"
    ));
    // Parent side: a referenced row cannot be deleted or re-keyed.
    assert!(matches!(
        delete(&db, "parents", 1),
        Err(Error::ForeignKeyViolation(_))
    ));
    let mut tx = db.begin_write().unwrap();
    assert!(matches!(
        tx.open_table("public", "parents")
            .unwrap()
            .update(&[ValueRef::Int64(1)], &refs(&parent(7))),
        Err(Error::ForeignKeyViolation(_))
    ));
    // Non-key parent updates are allowed.
    tx.open_table("public", "parents")
        .unwrap()
        .update(
            &[ValueRef::Int64(1)],
            &[ValueRef::Int64(1), ValueRef::Text("renamed")],
        )
        .unwrap();
    tx.commit().unwrap();
    assert!(delete(&db, "parents", 2).unwrap());
    // Re-pointing the child frees the parent.
    let mut tx = db.begin_write().unwrap();
    write(&db, "parents", &parent(3)).unwrap();
    drop(tx);
    tx = db.begin_write().unwrap();
    tx.open_table("public", "children")
        .unwrap()
        .update(&[ValueRef::Int64(1)], &refs(&child(1, Some(3), 1, None)))
        .unwrap();
    tx.open_table("public", "parents")
        .unwrap()
        .delete(&[ValueRef::Int64(1)])
        .unwrap();
    tx.commit().unwrap();
    // A parent and its child can be created and removed in one transaction.
    let mut tx = db.begin_write().unwrap();
    tx.open_table("public", "parents")
        .unwrap()
        .insert(&refs(&parent(10)))
        .unwrap();
    tx.open_table("public", "children")
        .unwrap()
        .insert(&refs(&child(10, Some(10), 1, None)))
        .unwrap();
    assert!(matches!(
        tx.open_table("public", "parents")
            .unwrap()
            .delete(&[ValueRef::Int64(10)]),
        Err(Error::ForeignKeyViolation(_))
    ));
    tx.open_table("public", "children")
        .unwrap()
        .delete(&[ValueRef::Int64(10)])
        .unwrap();
    tx.open_table("public", "parents")
        .unwrap()
        .delete(&[ValueRef::Int64(10)])
        .unwrap();
    tx.commit().unwrap();
    // The referenced parent cannot be dropped; the child can, which frees the parent.
    let mut tx = db.begin_write().unwrap();
    assert!(matches!(
        tx.drop_table("public", "parents"),
        Err(Error::ForeignKeyViolation(_))
    ));
    tx.drop_table("public", "children").unwrap();
    tx.drop_table("public", "parents").unwrap();
    tx.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn savepoint_rollback_discards_constraint_dependencies() {
    let files = files();
    let db = create(&files);
    setup(&db);
    write(&db, "parents", &parent(1)).unwrap();
    let mut tx = db.begin_write().unwrap();
    let failed: Result<()> = tx.with_savepoint(|tx| {
        tx.open_table("public", "children")?
            .insert(&refs(&child(1, Some(1), 1, None)))?;
        tx.open_table("public", "children")?
            .insert(&refs(&child(2, Some(1), 0, None)))
    });
    assert!(matches!(failed, Err(Error::CheckViolation(_))));
    assert!(
        tx.open_table("public", "children")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .is_none()
    );
    tx.commit().unwrap();
    // The rolled-back dependency on parent 1 does not make a later delete conflict.
    let mut other = db.begin_write().unwrap();
    other
        .open_table("public", "parents")
        .unwrap()
        .delete(&[ValueRef::Int64(1)])
        .unwrap();
    other.commit().unwrap();
    db.shutdown().unwrap();
}

#[test]
fn concurrent_parent_delete_and_child_insert_cannot_both_commit() {
    for child_first in [true, false] {
        let files = files();
        let db = create(&files);
        setup(&db);
        write(&db, "parents", &parent(1)).unwrap();
        // Both see parent 1 and no children.
        let mut inserting = db.begin_write().unwrap();
        let mut deleting = db.begin_write().unwrap();
        inserting
            .open_table("public", "children")
            .unwrap()
            .insert(&refs(&child(1, Some(1), 1, None)))
            .unwrap();
        assert!(
            deleting
                .open_table("public", "parents")
                .unwrap()
                .delete(&[ValueRef::Int64(1)])
                .unwrap()
        );
        if child_first {
            inserting.commit().unwrap();
            assert!(conflict(deleting.commit()));
        } else {
            deleting.commit().unwrap();
            assert!(conflict(inserting.commit()));
        }
        // Whatever committed, no child references a missing parent.
        let read = db.begin_read().unwrap();
        let has_parent = read
            .open_table("public", "parents")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .is_some();
        let has_child = read
            .open_table("public", "children")
            .unwrap()
            .get(&[ValueRef::Int64(1)])
            .unwrap()
            .is_some();
        assert!(has_parent || !has_child);
        drop(read);
        db.shutdown().unwrap();
    }
}

#[test]
fn self_references_and_composite_keys() {
    let files = files();
    let db = create(&files);
    // nodes(id BIGINT PRIMARY KEY, up BIGINT NULL REFERENCES nodes)
    let nodes = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("up", DataType::Int64).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table_with(
        "public",
        "nodes",
        nodes,
        TableConstraints::new().foreign_key(fk("nodes_up_fkey", "nodes")),
    )
    .unwrap();
    tx.commit().unwrap();
    let node =
        |id: i64, up: Option<i64>| vec![Value::Int64(id), up.map_or(Value::Null, Value::Int64)];
    write(&db, "nodes", &node(1, None)).unwrap();
    // A row may reference itself, and a batch may reference rows it inserts.
    write(&db, "nodes", &node(2, Some(2))).unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.open_table("public", "nodes")
        .unwrap()
        .insert_batch([
            refs(&node(4, Some(3))).as_slice(),
            refs(&node(3, Some(1))).as_slice(),
        ])
        .unwrap();
    tx.commit().unwrap();
    assert!(matches!(
        delete(&db, "nodes", 1),
        Err(Error::ForeignKeyViolation(_))
    ));
    // A self-referencing row can be deleted.
    assert!(delete(&db, "nodes", 2).unwrap());
    let mut tx = db.begin_write().unwrap();
    tx.drop_table("public", "nodes").unwrap();
    tx.commit().unwrap();

    // Composite primary key: lines(order_id, line) referenced by notes(order_id, line).
    let lines = TableDefinition::new(
        vec![
            Column::new("order_id", DataType::Int32),
            Column::new("line", DataType::Int16),
        ],
        vec![0, 1],
    )
    .unwrap();
    let notes = TableDefinition::new(
        vec![
            Column::new("id", DataType::Int64),
            Column::new("order_id", DataType::Int32).nullable(),
            Column::new("line", DataType::Int16).nullable(),
        ],
        vec![0],
    )
    .unwrap();
    let mut tx = db.begin_write().unwrap();
    tx.create_table("public", "lines", lines).unwrap();
    let mut composite = fk("notes_line_fkey", "lines");
    composite.columns = vec![1, 2];
    tx.create_table_with(
        "public",
        "notes",
        notes.clone(),
        TableConstraints::new().foreign_key(composite.clone()),
    )
    .unwrap();
    tx.commit().unwrap();
    write(&db, "lines", &[Value::Int32(7), Value::Int16(1)]).unwrap();
    write(
        &db,
        "notes",
        &[Value::Int64(1), Value::Int32(7), Value::Int16(1)],
    )
    .unwrap();
    // MATCH SIMPLE: any NULL component skips the check.
    write(
        &db,
        "notes",
        &[Value::Int64(2), Value::Int32(99), Value::Null],
    )
    .unwrap();
    assert!(matches!(
        write(
            &db,
            "notes",
            &[Value::Int64(3), Value::Int32(7), Value::Int16(2)]
        ),
        Err(Error::ForeignKeyViolation(_))
    ));
    // Mismatched types and column counts are rejected.
    let mut tx = db.begin_write().unwrap();
    let mut wrong = composite.clone();
    wrong.name = "wrong".into();
    wrong.columns = vec![1];
    assert!(matches!(
        tx.create_table_with(
            "public",
            "bad",
            notes.clone(),
            TableConstraints::new().foreign_key(wrong.clone())
        ),
        Err(Error::InvalidDefinition(_))
    ));
    wrong.columns = vec![2, 1];
    assert!(matches!(
        tx.create_table_with(
            "public",
            "bad",
            notes,
            TableConstraints::new().foreign_key(wrong)
        ),
        Err(Error::InvalidDefinition(_))
    ));
    drop(tx);
    db.shutdown().unwrap();
}

#[test]
fn constraints_survive_reopen_and_definitions_are_validated() {
    let files = files();
    {
        let db = create(&files);
        setup(&db);
        write(&db, "parents", &parent(1)).unwrap();
        write(&db, "children", &child(1, Some(1), 1, Some("x"))).unwrap();
        db.shutdown().unwrap();
    }
    let db = open(&files);
    assert!(matches!(
        write(&db, "children", &child(2, Some(1), 0, None)),
        Err(Error::CheckViolation(_))
    ));
    assert!(matches!(
        write(&db, "children", &child(2, Some(1), 1, Some("x"))),
        Err(Error::UniqueViolation(_))
    ));
    assert!(matches!(
        write(&db, "children", &child(2, Some(5), 1, None)),
        Err(Error::ForeignKeyViolation(_))
    ));
    assert!(matches!(
        delete(&db, "parents", 1),
        Err(Error::ForeignKeyViolation(_))
    ));
    let read = db.begin_read().unwrap();
    assert_eq!(
        read.open_table("public", "children")
            .unwrap()
            .verify_indexes()
            .unwrap()
            .entries,
        2
    );
    drop(read);

    let mut tx = db.begin_write().unwrap();
    let invalid = [
        // A CHECK must be BOOLEAN.
        TableConstraints::new().check("c", CheckExpr::Binary(CheckOp::Add, col(2), int(1))),
        // Operand types must agree.
        TableConstraints::new().check("c", CheckExpr::Binary(CheckOp::Eq, col(3), int(1))),
        // Duplicate constraint names.
        TableConstraints::new()
            .unique("same", vec![3])
            .check("same", CheckExpr::Literal(Value::Boolean(true))),
        // Unknown parent.
        TableConstraints::new().foreign_key(fk("f", "missing")),
    ];
    for constraints in invalid {
        assert!(
            tx.create_table_with("public", "bad", children(), constraints)
                .is_err()
        );
    }
    // A UNIQUE constraint name must not collide with an existing index name.
    assert!(matches!(
        tx.create_table_with(
            "public",
            "bad",
            children(),
            TableConstraints::new().unique("children_code_key", vec![3]),
        ),
        Err(Error::AlreadyExists)
    ));
    drop(tx);
    db.shutdown().unwrap();
}

#[test]
fn check_expressions_round_trip_and_reject_corruption() {
    let expr = CheckExpr::Binary(
        CheckOp::Or,
        Box::new(CheckExpr::IsNull(true, col(3))),
        Box::new(CheckExpr::Not(Box::new(CheckExpr::Binary(
            CheckOp::Lt,
            Box::new(CheckExpr::Negate(Box::new(CheckExpr::Widen(
                DataType::Int64,
                Box::new(CheckExpr::Literal(Value::Int32(3))),
            )))),
            col(2),
        )))),
    );
    expr.validate(&children()).unwrap();
    let mut bytes = Vec::new();
    expr.encode(&mut bytes).unwrap();
    let mut input = bytes.as_slice();
    assert_eq!(CheckExpr::decode(&mut input, 1).unwrap(), expr);
    assert!(input.is_empty());
    // Every truncation is rejected without panicking.
    for len in 0..bytes.len() {
        let mut input = &bytes[..len];
        assert!(CheckExpr::decode(&mut input, 1).is_err());
    }
    // Over-deep expressions are rejected.
    let mut deep = CheckExpr::Literal(Value::Boolean(true));
    for _ in 0..MAX_CHECK_DEPTH {
        deep = CheckExpr::Not(Box::new(deep));
    }
    assert!(matches!(
        deep.validate(&children()),
        Err(Error::LimitExceeded)
    ));
}
