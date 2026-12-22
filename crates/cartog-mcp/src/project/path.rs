//! Path canonicalization shared by project resolution and `file` arguments.

use std::path::{Path, PathBuf};

use crate::normalize_path;

/// Expand a leading `~` component; `~user` is left as written.
pub(super) fn expand_tilde(input: &str) -> PathBuf {
    let path = Path::new(input);
    match path.strip_prefix("~") {
        Ok(rest) => match std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            Some(home) => PathBuf::from(home).join(rest),
            None => path.to_path_buf(),
        },
        Err(_) => path.to_path_buf(),
    }
}

/// Canonical form of an absolute path that need not exist: the deepest existing
/// ancestor is canonicalized, so a symlinked parent still compares equal.
pub(super) fn canonical(path: &Path) -> PathBuf {
    if let Ok(resolved) = path.canonicalize() {
        return resolved;
    }
    let path = normalize_path(path);
    for ancestor in path.ancestors().skip(1) {
        if let (Ok(base), Ok(rest)) = (ancestor.canonicalize(), path.strip_prefix(ancestor)) {
            return base.join(rest);
        }
    }
    path
}
