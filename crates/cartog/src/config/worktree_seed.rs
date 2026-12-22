//! Decides whether a linked worktree's new index can be seeded from the main checkout.

use std::path::{Path, PathBuf};

use cartog_db::WorktreeSeed;

use super::{resolve_project_at, to_redaction_config, CartogConfig};

/// The seed for `db_path`, resolved from `cwd`.
///
/// Only the default per-worktree location is seeded: a path given by `--db`,
/// `CARTOG_DB` or `[database] path` may be shared or deliberately empty.
#[must_use]
pub fn resolve_worktree_seed(
    cwd: &Path,
    db_path: &Path,
    explicit_db: bool,
    config: &CartogConfig,
) -> Option<WorktreeSeed> {
    let configured = config.database.as_ref().is_some_and(|d| d.path.is_some());
    if explicit_db || configured || db_path.exists() {
        return None;
    }
    let root: PathBuf = cwd
        .ancestors()
        .find(|dir| cartog_core::is_git_root(dir))?
        .to_path_buf();
    if db_path != root.join(cartog_db::DB_DIR).join(cartog_db::DB_FILENAME) {
        return None;
    }
    let main = cartog_core::linked_worktree_main(&root)?;
    let source = resolve_project_at(&main).db_path;
    // The main checkout's own config may point at yet another project.
    if super::foreign_db_owner(&source, &main).is_some() {
        return None;
    }
    source.is_file().then_some(WorktreeSeed {
        source,
        root,
        redact: to_redaction_config(config).enabled,
    })
}
