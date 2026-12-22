//! Refuse a repository-chosen database that is another project's index.
//!
//! `[database] path` and a committed `.cartog` symlink come with a clone. Following
//! either would read another project's code, and `index` would overwrite it.

use std::path::{Path, PathBuf};

use cartog_registry::ProjectRow;

/// The project that owns `db_path` when it is not the one at `root`.
///
/// Only for paths the repository picked: `--db` and `CARTOG_DB` are the user's.
#[must_use]
pub fn foreign_db_owner(db_path: &Path, root: &Path) -> Option<PathBuf> {
    let root = root.canonicalize().ok()?;
    let db_path = root.join(db_path).canonicalize().ok()?;
    if db_path.starts_with(&root) {
        return None;
    }
    let listing = cartog_registry::list_projects(cartog_db::CURRENT_SCHEMA_VERSION);
    owner_among(&db_path, &root, &listing.projects)
}

/// `db_path` and `root` are canonical, and `db_path` is outside `root`.
fn owner_among(db_path: &Path, root: &Path, rows: &[ProjectRow]) -> Option<PathBuf> {
    let inferred = cartog_registry::infer_root_from_db_path(db_path);
    let recorded = rows
        .iter()
        .find(|r| r.db_path.canonicalize().is_ok_and(|p| p == db_path));
    let Some(row) = recorded else {
        return in_dot_cartog(db_path).then_some(inferred);
    };
    // A root that is gone was moved or deleted: nobody is left to protect.
    let owner = row.root.canonicalize().ok()?;
    // `serve` records the folder of a custom database as its root, project or not.
    let guessed = owner == inferred && !in_dot_cartog(db_path) && !is_project(&owner);
    (!guessed && !owner.starts_with(root)).then_some(owner)
}

fn in_dot_cartog(db_path: &Path) -> bool {
    db_path
        .parent()
        .is_some_and(|p| p.file_name().is_some_and(|n| n == cartog_db::DB_DIR))
}

fn is_project(dir: &Path) -> bool {
    cartog_core::is_git_root(dir) || dir.join(super::CONFIG_FILENAME).exists()
}

/// The folder whose files the current directory's index describes.
#[must_use]
pub fn current_project_root() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    let git_root = cwd.ancestors().find(|d| cartog_core::is_git_root(d));
    Some(git_root.unwrap_or(&cwd).to_path_buf())
}
