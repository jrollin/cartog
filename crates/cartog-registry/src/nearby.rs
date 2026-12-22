//! Indexed projects living under a folder that has no index of its own.

use std::path::Path;

use crate::model::Listing;

/// Folders, relative to `dir`, of the registered and non-missing projects strictly under it.
#[must_use]
pub fn projects_under(listing: &Listing, dir: &Path) -> Vec<String> {
    let canonical = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let dir = canonical(dir);
    let mut found: Vec<String> = listing
        .projects
        .iter()
        .filter(|r| !r.markers.missing)
        .filter_map(|r| {
            let root = canonical(&r.root);
            let rel = root.strip_prefix(&dir).ok()?;
            (!rel.as_os_str().is_empty()).then(|| rel.to_string_lossy().into_owned())
        })
        .collect();
    found.sort();
    found.dedup();
    found
}

/// The first `max` names, then how many more there are.
#[must_use]
pub fn name_some(names: &[String], total: usize, max: usize) -> String {
    let shown = &names[..names.len().min(max)];
    let mut out = shown.join(", ");
    let rest = total.saturating_sub(shown.len());
    if rest > 0 {
        out.push_str(&format!(" and {rest} more"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Markers, ProjectRow};
    use std::path::PathBuf;

    fn row(root: &str, missing: bool) -> ProjectRow {
        ProjectRow {
            id: root.to_string(),
            db_path: PathBuf::from(root).join(".cartog/db.sqlite"),
            root: PathBuf::from(root),
            name: root.to_string(),
            declared_name: None,
            description: None,
            languages: Vec::new(),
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
            markers: Markers {
                missing,
                ..Markers::default()
            },
        }
    }

    fn listing(projects: Vec<ProjectRow>) -> Listing {
        Listing {
            projects,
            available: true,
        }
    }

    #[test]
    fn lists_only_live_projects_strictly_under_the_folder() {
        let rows = listing(vec![
            row("/w/b", false),
            row("/w/team/a", false),
            row("/w", false),
            row("/w/gone", true),
            row("/elsewhere/c", false),
            row("/wide/d", false),
        ]);

        assert_eq!(projects_under(&rows, Path::new("/w")), ["b", "team/a"]);
    }

    #[test]
    fn an_unavailable_registry_means_no_projects() {
        assert!(projects_under(&Listing::unavailable(), Path::new("/w")).is_empty());
    }

    #[test]
    fn naming_some_counts_the_rest() {
        let names: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();

        assert_eq!(name_some(&names, 3, 2), "a, b and 1 more");
        assert_eq!(name_some(&names, 3, 5), "a, b, c");
    }
}
