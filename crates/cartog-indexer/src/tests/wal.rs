//! A write pass leaves the WAL reset, so a long-lived `serve` doesn't keep it at peak size.

use crate::*;

#[test]
fn a_pass_that_changed_the_index_leaves_the_wal_at_zero_bytes() {
    let src = tempfile::tempdir().unwrap();
    for i in 0..50 {
        std::fs::write(
            src.path().join(format!("m{i}.py")),
            format!("def f{i}():\n    return g{i}()\n\ndef g{i}():\n    return {i}\n"),
        )
        .unwrap();
    }
    let store = tempfile::tempdir().unwrap();
    let db_path = store.path().join("db.sqlite");
    let db = cartog_db::Database::open(&db_path, cartog_db::DEFAULT_EMBEDDING_DIM).unwrap();

    let result = index_directory(
        &db,
        src.path(),
        false,
        false,
        None,
        None,
        crate::RedactionConfig::disabled(),
        &std::collections::HashMap::new(),
        &crate::WalkFilter::unrestricted(),
    )
    .unwrap();

    assert!(
        result.dirty_files > 0,
        "precondition: the pass wrote something"
    );
    assert_eq!(
        std::fs::metadata(store.path().join("db.sqlite-wal"))
            .unwrap()
            .len(),
        0,
        "index_directory must reset the WAL after a pass that changed the index"
    );
}
