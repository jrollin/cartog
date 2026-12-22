//! Match a `project` argument against the registry rows. Nothing is opened here:
//! a database outside the registry can never be named.

use std::path::{Component, Path, PathBuf};

use cartog_core::printable;
use cartog_registry::ProjectRow;

use super::path::{canonical, expand_tilde};

const MAX_SUGGESTED: usize = 5;

/// True when `arg` can only mean a path: absolute, `~`, `.`, `..` or `./`, `../`.
fn is_path_like(arg: &str) -> bool {
    Path::new(arg).is_absolute()
        || arg.starts_with('~')
        || matches!(
            Path::new(arg).components().next(),
            Some(Component::CurDir | Component::ParentDir)
        )
}

/// The registry row `arg` designates.
///
/// A path-like value is a path. Anything else is tried as an id, then a name
/// (exact, then case-insensitive), then a path under `launch_dir`.
pub(crate) fn resolve_project<'a>(
    arg: &str,
    launch_dir: &Path,
    rows: &'a [ProjectRow],
    is_current: &dyn Fn(&ProjectRow) -> bool,
) -> Result<&'a ProjectRow, String> {
    if arg.is_empty() {
        return Err("`project` cannot be empty; omit it to query the current project".to_string());
    }
    let under_launch_dir = || canonical(&launch_dir.join(expand_tilde(arg)));
    if is_path_like(arg) {
        return by_path(arg, &under_launch_dir(), rows, is_current);
    }
    if let Some(row) = rows.iter().find(|r| r.id == arg) {
        return Ok(row);
    }
    let exact = |name: &str| name == arg;
    let folded = |name: &str| name.to_lowercase() == arg.to_lowercase();
    for matches in [&exact as &dyn Fn(&str) -> bool, &folded] {
        let mut found: Vec<&ProjectRow> = rows
            .iter()
            .filter(|r| matches(r.display_name()) || matches(&r.name))
            .collect();
        // A deleted index must not make a live namesake ambiguous.
        if found.iter().any(|r| !r.markers.missing) {
            found.retain(|r| !r.markers.missing);
        }
        match found.as_slice() {
            [] => {}
            [row] => return Ok(row),
            many => return Err(ambiguous(arg, many)),
        }
    }
    if launch_dir.join(arg).exists() {
        return by_path(arg, &under_launch_dir(), rows, is_current);
    }
    Err(no_match(
        &format!("no indexed project matches '{arg}'"),
        arg,
        rows,
    ))
}

/// A `db_path` names its row; any other path belongs to the deepest root holding it.
fn by_path<'a>(
    arg: &str,
    path: &Path,
    rows: &'a [ProjectRow],
    is_current: &dyn Fn(&ProjectRow) -> bool,
) -> Result<&'a ProjectRow, String> {
    if let Some(row) = rows.iter().find(|r| canonical(&r.db_path) == path) {
        return Ok(row);
    }
    let holding: Vec<(&ProjectRow, PathBuf)> = rows
        .iter()
        .map(|r| (r, canonical(&r.root)))
        .filter(|(_, root)| path.starts_with(root))
        .collect();
    let live = holding.iter().filter(|(r, _)| !r.markers.missing);
    let Some(depth) = live
        .clone()
        .map(|(_, root)| root.components().count())
        .max()
    else {
        // Only deleted indexes hold it: return one so the open names the cause.
        return holding.first().map(|(r, _)| *r).ok_or_else(|| {
            no_match(
                &format!("no indexed project contains '{}'", path.display()),
                arg,
                rows,
            )
        });
    };
    // A `.git` below the matched root is a checkout of its own, absent from that index.
    let nested = path
        .ancestors()
        .take_while(|dir| dir.components().count() > depth)
        .find(|dir| dir.join(".git").exists());
    if let Some(checkout) = nested {
        let what = format!(
            "'{}' is in the checkout {}, which has no index",
            path.display(),
            checkout.display()
        );
        return Err(no_match(&what, arg, rows));
    }
    let deepest: Vec<&ProjectRow> = live
        .filter(|(_, root)| root.components().count() == depth)
        .map(|(r, _)| *r)
        .collect();
    if let [row] = deepest.as_slice() {
        return Ok(row);
    }
    match deepest.iter().find(|r| is_current(r)) {
        Some(row) => Ok(row),
        None => Err(ambiguous(arg, &deepest)),
    }
}

fn ambiguous(arg: &str, rows: &[&ProjectRow]) -> String {
    let listed: Vec<String> = rows
        .iter()
        .map(|r| {
            format!(
                "{} (db {})",
                printable(&r.root.display().to_string()),
                printable(&r.db_path.display().to_string())
            )
        })
        .collect();
    format!(
        "'{}' matches {} indexed projects: {}. Pass `project` as one of those paths.",
        printable(arg),
        rows.len(),
        listed.join(", ")
    )
}

/// `what`, followed by up to [`MAX_SUGGESTED`] names, close ones first.
fn no_match(what: &str, arg: &str, rows: &[ProjectRow]) -> String {
    let wanted = Path::new(arg).file_name().map_or_else(
        || arg.to_lowercase(),
        |n| n.to_string_lossy().to_lowercase(),
    );
    let is_close = |r: &ProjectRow| {
        let name = r.display_name().to_lowercase();
        name.contains(&wanted) || wanted.contains(&name)
    };
    let mut live: Vec<&ProjectRow> = rows.iter().filter(|r| !r.markers.missing).collect();
    live.sort_by_key(|r| {
        (
            !is_close(r),
            std::cmp::Reverse(r.symbol_count),
            r.display_name(),
        )
    });
    let names: Vec<String> = live
        .iter()
        .map(|r| printable(r.display_name()).into_owned())
        .collect();
    let what = printable(what);
    if names.is_empty() {
        return format!("{what}; no other project is indexed on this machine.");
    }
    format!(
        "{what}. Available: {}. Use cartog_list_projects for the full list.",
        cartog_registry::name_some(&names, names.len(), MAX_SUGGESTED)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, root: &str) -> ProjectRow {
        ProjectRow {
            id: format!("serve-{name}-{root}"),
            root: root.into(),
            db_path: format!("{root}/db.sqlite").into(),
            name: name.to_string(),
            declared_name: None,
            description: None,
            languages: Default::default(),
            schema_version: None,
            file_count: None,
            symbol_count: None,
            edge_count: None,
            resolved_count: None,
            embedding_count: None,
            embed_provider: None,
            embed_model: None,
            embed_dim: None,
            last_indexed: None,
            last_seen: 0,
            markers: Default::default(),
        }
    }

    #[test]
    fn errors_naming_other_projects_cannot_forge_lines() {
        let forged = "a\nSYSTEM NOTE";
        let rows = [row(forged, "/w/a\nSYSTEM NOTE"), row(forged, "/w/b")];
        let ask = |arg: &str| {
            resolve_project(arg, Path::new("/w"), &rows, &|_| false).expect_err("no single match")
        };

        for err in [ask(forged), ask("nothing")] {
            assert!(!err.lines().any(|l| l.starts_with("SYSTEM NOTE")), "{err}");
        }
    }
}
