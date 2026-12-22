//! The first pass over a seeded copy re-judges heuristic edges and keeps LSP verdicts.

use super::visible_dir;
#[cfg(feature = "lsp")]
use crate::ProgressUpdate;
use crate::{index_directory, RedactionConfig, WalkFilter};
use cartog_db::{Database, RESOLVE_PENDING_KEY};

fn index(db: &Database, root: &std::path::Path) {
    index_directory(
        db,
        root,
        false,
        false,
        None,
        None,
        RedactionConfig::default(),
        &std::collections::HashMap::new(),
        &WalkFilter::unrestricted(),
    )
    .unwrap();
}

#[test]
fn seeded_pass_keeps_lsp_edges_and_unresolves_those_whose_target_is_gone() {
    let tmp = tempfile::TempDir::new().unwrap();
    let root = visible_dir(&tmp, "p");
    std::fs::write(root.join("lib.py"), "def kept():\n    pass\n").unwrap();
    std::fs::write(root.join("gone.py"), "def doomed():\n    pass\n").unwrap();
    std::fs::write(
        root.join("use.py"),
        "def run():\n    kept_alias()\n    doomed_alias()\n",
    )
    .unwrap();
    let db = Database::open_memory().unwrap();
    index(&db, &root);
    // Stand in for an LSP pass resolving names the heuristic cannot.
    db.reset_all_unresolvable().unwrap();
    for edge in db.unresolved_edges().unwrap() {
        let target = if edge.target_name == "kept_alias" {
            "lib.py:function:kept"
        } else {
            "gone.py:function:doomed"
        };
        db.update_edge_target(edge.edge_id, target).unwrap();
    }
    db.set_metadata(RESOLVE_PENDING_KEY, "1").unwrap();
    std::fs::remove_file(root.join("gone.py")).unwrap();

    index(&db, &root);

    let edges = db.callees("run").unwrap();
    let targets: Vec<_> = edges.iter().map(|e| e.target_id.as_deref()).collect();
    assert!(
        targets.contains(&Some("lib.py:function:kept")),
        "{targets:?}"
    );
    assert!(
        !targets.contains(&Some("gone.py:function:doomed")),
        "{targets:?}"
    );
    assert_eq!(db.get_metadata(RESOLVE_PENDING_KEY).unwrap(), None);
}

/// A worktree identical to the main checkout has no dirty file, yet its copy never had
/// this checkout's LSP pass.
#[cfg(feature = "lsp")]
#[test]
fn a_seeded_copy_gets_an_lsp_pass_even_when_no_file_changed() {
    let tmp = tempfile::TempDir::new().unwrap();
    let root = visible_dir(&tmp, "p");
    std::fs::write(root.join("use.py"), "def run():\n    elsewhere()\n").unwrap();
    let db = Database::open_memory().unwrap();
    index(&db, &root);
    db.set_metadata(RESOLVE_PENDING_KEY, "1").unwrap();
    // No real server: the pass still reports how many edges it was given.
    let no_server = [(
        "python".to_string(),
        vec!["/nonexistent/server".to_string()],
    )]
    .into();
    let asked = std::sync::atomic::AtomicBool::new(false);
    let progress = |update: ProgressUpdate| {
        if matches!(update, ProgressUpdate::ResolvingLsp { .. }) {
            asked.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    };

    index_directory(
        &db,
        &root,
        false,
        true,
        Some(&progress),
        None,
        RedactionConfig::default(),
        &no_server,
        &WalkFilter::unrestricted(),
    )
    .unwrap();

    assert!(asked.load(std::sync::atomic::Ordering::SeqCst));
}
