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

#[test]
fn wal_size_is_zero_without_a_wal_file() {
    let db = Database::open_memory().unwrap();

    assert_eq!(db.wal_size_bytes(), 0);
}

#[test]
fn wal_size_reports_the_wal_file_length() {
    let tmp = tempfile::tempdir().unwrap();
    let db = Database::open(tmp.path().join("wal.db"), DEFAULT_EMBEDDING_DIM).unwrap();
    db.set_metadata("k", "v").unwrap();

    let len = std::fs::metadata(tmp.path().join("wal.db-wal"))
        .unwrap()
        .len();

    assert!(len > 0, "precondition: the write filled the WAL");
    assert_eq!(db.wal_size_bytes(), len);
}

#[test]
fn wal_at_the_threshold_does_not_warn() {
    assert_eq!(wal_size_warning(WAL_WARN_BYTES), None);
}

#[test]
fn wal_above_the_threshold_warns_with_size_and_fix() {
    let warning = wal_size_warning(300 * 1024 * 1024).expect("over threshold");

    assert!(
        warning.contains("300 MiB") && warning.contains("cartog serve"),
        "{warning}"
    );
}
