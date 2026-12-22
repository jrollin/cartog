//! Which projects come first. Results are never compared across projects.

use std::cmp::Ordering;

use super::project::ProjectSearch;

/// Projects shown by a fan-out; every project has some nearest neighbour.
pub const SHOWN_PROJECTS: usize = 10;

/// Matching projects, best first.
#[derive(Debug)]
pub struct Ranked<T> {
    pub shown: Vec<(T, ProjectSearch)>,
    /// Matching projects beyond [`SHOWN_PROJECTS`], best first.
    pub more: Vec<T>,
    /// Projects without a match whose vectors were not used.
    pub unmatched_keyword_only: usize,
}

/// Order by closest vector hit, then the projects without one in their given order.
#[must_use]
pub fn rank<T>(found: Vec<(T, ProjectSearch)>) -> Ranked<T> {
    let unmatched_keyword_only = found
        .iter()
        .filter(|(_, s)| s.results.is_empty() && s.keyword_only.is_some())
        .count();
    let mut shown: Vec<_> = found
        .into_iter()
        .filter(|(_, s)| !s.results.is_empty())
        .collect();
    shown.sort_by(|(_, a), (_, b)| match (a.distance, b.distance) {
        (Some(a), Some(b)) => a.total_cmp(&b),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    });
    let more = shown
        .split_off(shown.len().min(SHOWN_PROJECTS))
        .into_iter()
        .map(|(item, _)| item)
        .collect();
    Ranked {
        shown,
        more,
        unmatched_keyword_only,
    }
}

/// How the projects are ordered, stated in every answer.
#[must_use]
pub fn order_note(embedded: bool) -> &'static str {
    if embedded {
        "Project order is a heuristic (closest vector match first, keyword-only projects \
         last); ranking is within a project only."
    } else {
        "Projects are ordered largest first; ranking is within a project only."
    }
}
