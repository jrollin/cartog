//! WAL size after a write pass.

use crate::*;

#[test]
fn checkpoint_truncate_empties_the_wal_file_while_the_connection_stays_open() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("wal.db");
    let db = Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap();
    let symbols: Vec<Symbol> = (0..2000)
        .map(|i| super::test_symbol(&format!("f{i}"), SymbolKind::Function, "src/a.py", i))
        .collect();
    db.insert_symbols(&symbols).unwrap();
    let wal = tmp.path().join("wal.db-wal");
    assert!(
        std::fs::metadata(&wal).unwrap().len() > 0,
        "precondition: the write filled the WAL"
    );

    db.checkpoint_truncate();

    assert_eq!(
        std::fs::metadata(&wal).unwrap().len(),
        0,
        "a TRUNCATE checkpoint with no reader must reset the WAL to 0 bytes"
    );
}

#[test]
fn checkpoint_truncate_skips_quickly_when_a_reader_blocks_it_despite_a_long_lock_wait() {
    let tmp = tempfile::tempdir().unwrap();
    let db_path = tmp.path().join("wal.db");
    let mut db = Database::open(&db_path, DEFAULT_EMBEDDING_DIM).unwrap();
    db.wait_for_writers(std::time::Duration::from_secs(10), || false, || {})
        .unwrap();
    let reader = Connection::open(&db_path).unwrap();
    reader
        .execute_batch("BEGIN; SELECT count(*) FROM metadata;")
        .unwrap();
    db.set_metadata("after_reader", "1").unwrap();

    let start = std::time::Instant::now();
    db.checkpoint_truncate();
    let elapsed = start.elapsed();
    reader.execute_batch("COMMIT;").unwrap();

    // Own 250 ms timeout vs the main connection's 10 s wait budget.
    assert!(
        elapsed < std::time::Duration::from_secs(2),
        "the checkpoint must use its own short timeout (250ms), not the connection's 10s lock \
         wait; took {elapsed:?}"
    );
}
