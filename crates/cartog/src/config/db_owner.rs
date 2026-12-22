//! Refuse a repository-chosen database that is another project's index.
//!
//! `[database] path` and a committed `.cartog` symlink come with a clone. Following
//! either would read another project's code, and `index` would overwrite it.

use std::path::{Component, Path, PathBuf};

use cartog_registry::ProjectRow;

/// Links followed while resolving a database that does not exist yet.
const MAX_DANGLING_LINKS: u8 = 8;

/// The project that owns `db_path` when the one at `root` may not use it.
///
/// Only for paths the repository picked: `--db` and `CARTOG_DB` are the user's.
#[must_use]
pub fn foreign_db_owner(db_path: &Path, root: &Path) -> Option<PathBuf> {
    let root = root.canonicalize().ok()?;
    let db_path = resolve_on_disk(&root.join(db_path), 0);
    if db_path.starts_with(&root) {
        return None;
    }
    let listing = cartog_registry::list_projects(cartog_db::CURRENT_SCHEMA_VERSION);
    let owner = owner_of(&db_path, &listing.projects)?;
    (!may_use(&root, &owner)).then_some(owner)
}

/// The project `db_path` belongs to, if one can be told. `db_path` is resolved.
fn owner_of(db_path: &Path, rows: &[ProjectRow]) -> Option<PathBuf> {
    let conventional = conventional_dir(db_path);
    let inferred = cartog_registry::infer_root_from_db_path(db_path);
    let mut recorded = rows
        .iter()
        .filter(|r| resolve_on_disk(&r.db_path, 0) == db_path)
        // A root that is gone was moved or deleted: nobody is left to protect.
        .filter_map(|r| r.root.canonicalize().ok())
        .peekable();
    if recorded.peek().is_none() {
        return conventional.filter(|dir| is_project(dir));
    }
    // 0.38.0 `serve` recorded the folder of a custom database as its root, project or not.
    recorded.find(|owner| conventional.is_some() || *owner != inferred || is_project(owner))
}

/// Whether the project at `root` may use the index of the one at `owner`.
fn may_use(root: &Path, owner: &Path) -> bool {
    if owner.starts_with(root) {
        return true;
    }
    let Some(repo) = enclosing_git_root(root) else {
        return false;
    };
    // A monorepo package sharing the repository's index.
    if owner == repo {
        return true;
    }
    let Some(main) = cartog_core::linked_worktree_main(repo) else {
        return false;
    };
    // A sibling worktree can be the recorded writer of the main checkout's index.
    owner.starts_with(&main)
        || enclosing_git_root(owner)
            .and_then(cartog_core::linked_worktree_main)
            .is_some_and(|other| other == main)
}

fn enclosing_git_root(dir: &Path) -> Option<&Path> {
    dir.ancestors().find(|d| cartog_core::is_git_root(d))
}

/// `<dir>` when `db_path` is `<dir>/.cartog/db.sqlite`.
fn conventional_dir(db_path: &Path) -> Option<PathBuf> {
    let dot_cartog = db_path.parent()?;
    let conventional = db_path.file_name()? == cartog_db::DB_FILENAME
        && dot_cartog.file_name()? == cartog_db::DB_DIR;
    conventional.then(|| dot_cartog.parent().map(Path::to_path_buf))?
}

fn is_project(dir: &Path) -> bool {
    cartog_core::is_git_root(dir) || dir.join(super::CONFIG_FILENAME).exists()
}

/// Where opening `path` would land, even if the database does not exist yet.
fn resolve_on_disk(path: &Path, links: u8) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            // `out` holds no symlink, and a missing folder is created as a real one.
            Component::ParentDir => {
                out.pop();
            }
            Component::Prefix(_) | Component::RootDir => out.push(part),
            Component::Normal(name) => {
                out.push(name);
                if let Ok(real) = out.canonicalize() {
                    out = real;
                } else if let Ok(target) = out.read_link() {
                    if links < MAX_DANGLING_LINKS {
                        out.pop();
                        out = resolve_on_disk(&out.join(target), links + 1);
                    }
                }
            }
        }
    }
    out
}

/// The project this run belongs to: the folder of the config that chose the
/// database, else the enclosing git root or the current directory.
#[must_use]
pub fn current_project_root(db_config: Option<&Path>) -> Option<PathBuf> {
    if let Some(folder) = db_config.and_then(Path::parent) {
        return Some(folder.to_path_buf());
    }
    let cwd = std::env::current_dir().ok()?;
    Some(enclosing_git_root(&cwd).unwrap_or(&cwd).to_path_buf())
}
