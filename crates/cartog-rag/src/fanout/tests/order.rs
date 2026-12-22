//! Project ordering and the shown-project limit.

use cartog_core::{Symbol, SymbolKind};

use crate::fanout::{rank, ProjectSearch, SHOWN_PROJECTS};
use crate::search::SearchResult;

fn answer(hits: usize, distance: Option<f64>, keyword_only: bool) -> ProjectSearch {
    let result = SearchResult {
        symbol: Symbol::new("f", SymbolKind::Function, "a.py", 1, 2, 0, 1, None),
        content: None,
        rrf_score: 0.0,
        rerank_score: None,
        sources: Vec::new(),
    };
    ProjectSearch {
        results: vec![result; hits],
        distance,
        keyword_only: keyword_only.then(|| "no embeddings".to_string()),
    }
}

#[test]
fn closest_projects_come_first_and_keyword_only_ones_last() {
    let ranked = rank(vec![
        ("keyword-big", answer(1, None, true)),
        ("far", answer(1, Some(0.9), false)),
        ("keyword-small", answer(1, None, true)),
        ("near", answer(1, Some(0.1), false)),
    ]);

    let names: Vec<_> = ranked.shown.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, ["near", "far", "keyword-big", "keyword-small"]);
}

#[test]
fn only_the_best_projects_are_shown_and_the_rest_are_named() {
    let found = (0..13)
        .rev()
        .map(|i| (i, answer(1, Some(f64::from(i)), false)))
        .chain([(99, answer(0, None, true))])
        .collect();

    let ranked = rank(found);

    assert_eq!(ranked.shown.len(), SHOWN_PROJECTS);
    assert_eq!(ranked.shown[0].0, 0);
    assert_eq!(ranked.more, [10, 11, 12]);
    assert_eq!(ranked.unmatched_keyword_only, 1);
}
