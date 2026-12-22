//! Seeding a linked worktree's database: what survives the copy and when it is refused.

use std::path::{Path, PathBuf};

use cartog_core::{FileInfo, Symbol, SymbolKind};

use crate::{publish, Database, WorktreeSeed, DEFAULT_EMBEDDING_DIM, RESOLVE_PENDING_KEY};

struct Fixture {
    _tmp: tempfile::TempDir,
    root: PathBuf,
    target: PathBuf,
    seed: WorktreeSeed,
}

fn vector(hot: usize) -> Vec<u8> {
    (0..DEFAULT_EMBEDDING_DIM)
        .flat_map(|i| f32::from(u8::from(i == hot)).to_le_bytes())
        .collect()
}

fn symbol(name: &str) -> Symbol {
    Symbol::new(name, SymbolKind::Function, "a.py", 1, 2, 0, 10, None)
}

fn fixture() -> Fixture {
    let tmp = tempfile::TempDir::new().unwrap();
    let root = tmp.path().join("wt");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("a.py"), "x = 1\n").unwrap();
    let source = tmp.path().join("main/.cartog/db.sqlite");
    let db = Database::open(&source, DEFAULT_EMBEDDING_DIM).unwrap();
    db.upsert_file(&FileInfo {
        path: "a.py".into(),
        last_modified: 0.0,
        hash: "h".into(),
        language: "python".into(),
        num_symbols: 2,
    })
    .unwrap();
    let symbols = [symbol("gone"), symbol("alpha"), symbol("beta")];
    db.insert_symbols(&symbols).unwrap();
    for (hot, sym) in symbols.iter().enumerate() {
        db.upsert_symbol_content(&sym.id, &sym.name, &format!("body of {}", sym.name), "h")
            .unwrap();
        let id = db.get_or_create_embedding_id(&sym.id).unwrap();
        db.upsert_embedding(id, &vector(hot)).unwrap();
    }
    // Leave a rowid gap: the FTS index is keyed on rowids the copy must keep.
    db.delete_symbols_in_tx(std::slice::from_ref(&symbols[0].id))
        .unwrap();
    db.set_metadata("last_commit", "abc").unwrap();
    db.set_metadata("redact_secrets", "true").unwrap();
    db.log_query("search", "cli");
    drop(db);
    Fixture {
        target: root.join(".cartog/db.sqlite"),
        seed: WorktreeSeed {
            source,
            root: root.clone(),
            redact: true,
        },
        root,
        _tmp: tmp,
    }
}

fn leftovers(target: &Path) -> Vec<String> {
    std::fs::read_dir(target.parent().unwrap())
        .map(|dir| {
            dir.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.contains(".seed-"))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn seeded_copy_keeps_vector_and_text_search() {
    let f = fixture();

    let from = f.seed.apply(&f.target, &f.root);

    assert_eq!(from.as_deref(), Some(f.seed.source.as_path()));
    let db = Database::open(&f.target, DEFAULT_EMBEDDING_DIM).unwrap();
    let beta = symbol("beta").id;
    let nearest = db.vector_search(&vector(2), 1).unwrap()[0].0;
    assert_eq!(db.get_or_create_embedding_id(&beta).unwrap(), nearest);
    assert_eq!(db.embedding_count().unwrap(), 2);
    assert_eq!(db.fts5_search("beta", 5).unwrap(), vec![beta]);
    assert!(leftovers(&f.target).is_empty());
}

#[test]
fn seeded_copy_drops_checkout_local_rows() {
    let f = fixture();

    f.seed.apply(&f.target, &f.root).unwrap();

    let db = Database::open(&f.target, DEFAULT_EMBEDDING_DIM).unwrap();
    assert_eq!(db.get_metadata("last_commit").unwrap(), None);
    assert_eq!(db.savings_breakdown().unwrap().total_queries, 0);
    assert!(db.get_metadata(RESOLVE_PENDING_KEY).unwrap().is_some());
    let source = Database::open_readonly(&f.seed.source).unwrap();
    assert_eq!(
        source.get_metadata("last_commit").unwrap().as_deref(),
        Some("abc")
    );
    assert_eq!(source.savings_breakdown().unwrap().total_queries, 1);
}

#[test]
fn existing_target_is_never_replaced() {
    let f = fixture();
    std::fs::create_dir_all(f.target.parent().unwrap()).unwrap();
    std::fs::write(&f.target, "mine").unwrap();

    let from = f.seed.apply(&f.target, &f.root);

    assert_eq!(from, None);
    assert_eq!(std::fs::read(&f.target).unwrap(), b"mine");
}

#[test]
fn leftover_wal_blocks_seeding() {
    let f = fixture();
    std::fs::create_dir_all(f.target.parent().unwrap()).unwrap();
    std::fs::write(f.target.with_file_name("db.sqlite-wal"), "stale").unwrap();

    assert_eq!(f.seed.apply(&f.target, &f.root), None);
    assert!(!f.target.exists());
}

#[test]
fn another_index_root_is_not_seeded() {
    let f = fixture();
    let sub = f.root.join("sub");
    std::fs::create_dir_all(&sub).unwrap();

    assert_eq!(f.seed.apply(&f.target, &sub), None);
    assert!(!f.target.exists());
}

#[test]
fn source_sharing_no_file_is_not_seeded() {
    let f = fixture();
    std::fs::remove_file(f.root.join("a.py")).unwrap();

    assert_eq!(f.seed.apply(&f.target, &f.root), None);
    assert!(!f.target.exists());
}

#[test]
fn other_schema_version_is_not_seeded_nor_migrated() {
    let f = fixture();
    let db = Database::open(&f.seed.source, DEFAULT_EMBEDDING_DIM).unwrap();
    db.set_metadata("schema_version", "1").unwrap();
    drop(db);

    assert_eq!(f.seed.apply(&f.target, &f.root), None);
    assert!(!f.target.exists());
    assert_eq!(crate::read_schema_version_at(&f.seed.source).unwrap(), 1);
}

#[test]
fn corrupt_source_is_not_seeded_and_leaves_no_temp() {
    let f = fixture();
    std::fs::write(&f.seed.source, vec![7u8; 8192]).unwrap();

    assert_eq!(f.seed.apply(&f.target, &f.root), None);
    assert!(!f.target.exists());
    assert!(leftovers(&f.target).is_empty());
}

#[test]
fn publish_does_not_replace_a_database_created_meanwhile() {
    let tmp = tempfile::TempDir::new().unwrap();
    let (temp, target) = (tmp.path().join("copy"), tmp.path().join("db.sqlite"));
    std::fs::write(&temp, "copy").unwrap();
    std::fs::write(&target, "theirs").unwrap();

    assert!(!publish(&temp, &target).unwrap());
    assert_eq!(std::fs::read(&target).unwrap(), b"theirs");
}

#[test]
fn stale_temp_from_a_killed_run_is_swept() {
    let f = fixture();
    let dir = f.target.parent().unwrap();
    std::fs::create_dir_all(dir).unwrap();
    let stale = std::fs::File::create(dir.join("db.sqlite.seed-1-1")).unwrap();
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7200);
    stale.set_modified(old).unwrap();
    std::fs::write(dir.join("db.sqlite.seed-2-2"), "in flight").unwrap();

    f.seed.apply(&f.target, &f.root).unwrap();

    assert_eq!(leftovers(&f.target), vec!["db.sqlite.seed-2-2".to_string()]);
}

#[test]
fn source_without_a_redaction_record_is_not_seeded_when_redacting() {
    let f = fixture();
    let db = Database::open(&f.seed.source, DEFAULT_EMBEDDING_DIM).unwrap();
    db.delete_metadata("redact_secrets").unwrap();
    drop(db);

    assert_eq!(f.seed.apply(&f.target, &f.root), None);
    assert!(!f.target.exists());
}

#[test]
fn source_without_a_redaction_record_is_seeded_when_not_redacting() {
    let f = fixture();
    let db = Database::open(&f.seed.source, DEFAULT_EMBEDDING_DIM).unwrap();
    db.delete_metadata("redact_secrets").unwrap();
    drop(db);
    let seed = WorktreeSeed {
        redact: false,
        ..f.seed.clone()
    };

    assert!(seed.apply(&f.target, &f.root).is_some());
}

#[cfg(unix)]
#[test]
fn seeded_copy_is_no_more_readable_than_its_source() {
    use std::os::unix::fs::PermissionsExt;
    let f = fixture();
    let owner_only = std::fs::Permissions::from_mode(0o600);
    std::fs::set_permissions(&f.seed.source, owner_only).unwrap();

    f.seed.apply(&f.target, &f.root).unwrap();

    let mode = f.target.metadata().unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "{mode:o}");
}
