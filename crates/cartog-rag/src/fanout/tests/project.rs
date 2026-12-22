//! One project: vector compatibility, fallback and the read-only guarantee.

use cartog_db::Database;
use tempfile::TempDir;

use super::{project, Stub};
use crate::fanout::{embed_query_once, search_project, FanoutQuery, QueryEmbedding};
use crate::search::{KindFilter, SearchTuning};

fn query<'a>(embedding: Option<&'a QueryEmbedding>) -> FanoutQuery<'a> {
    FanoutQuery {
        text: "canary rollout",
        embedding,
        limit: 3,
        kind: KindFilter::CodeOnly,
        tuning: SearchTuning::default(),
        searcher: "this run",
    }
}

#[test]
fn comparable_vectors_give_a_distance_that_orders_projects() {
    let dir = TempDir::new().unwrap();
    let near = project(dir.path(), "near", Some(&mut Stub::new(0.5)));
    let far = project(dir.path(), "far", Some(&mut Stub::new(0.9)));
    let mut provider = Stub::new(0.5);
    let embedding = embed_query_once(&mut provider, "canary rollout").unwrap();

    let near = search_project(&near, dir.path(), &query(Some(&embedding))).unwrap();
    let far = search_project(&far, dir.path(), &query(Some(&embedding))).unwrap();

    assert!(near.keyword_only.is_none(), "{:?}", near.keyword_only);
    assert!(
        near.distance.unwrap() < far.distance.unwrap(),
        "near {:?} far {:?}",
        near.distance,
        far.distance
    );
    assert_eq!(provider.queries, 1, "searching must reuse the query vector");
}

#[test]
fn vectors_from_another_model_are_not_compared() {
    let dir = TempDir::new().unwrap();
    let mut theirs = Stub {
        model: "other-model",
        ..Stub::new(0.5)
    };
    let db = project(dir.path(), "other", Some(&mut theirs));
    let embedding = embed_query_once(&mut Stub::new(0.5), "canary rollout").unwrap();

    let found = search_project(&db, dir.path(), &query(Some(&embedding))).unwrap();

    assert_eq!(found.distance, None, "a foreign model's distance is noise");
    let reason = found.keyword_only.expect("marked keyword-only");
    assert!(
        reason.contains("stub/other-model (384d), this run uses stub/stub-model (384d)"),
        "{reason}"
    );
    assert_eq!(found.results.len(), 1, "keywords still match");
}

#[test]
fn a_project_without_embeddings_is_keyword_only_with_the_fix() {
    let dir = TempDir::new().unwrap();
    let db = project(dir.path(), "bare", None);
    let embedding = embed_query_once(&mut Stub::new(0.5), "canary rollout").unwrap();

    let found = search_project(&db, dir.path(), &query(Some(&embedding))).unwrap();

    let reason = found.keyword_only.expect("marked keyword-only");
    assert!(reason.contains("has no embeddings"), "{reason}");
    assert!(reason.contains("cartog rag index ."), "{reason}");
    assert_eq!(found.results.len(), 1);
}

#[test]
fn searching_never_writes_to_the_project() {
    let dir = TempDir::new().unwrap();
    let mut theirs = Stub {
        model: "other-model",
        ..Stub::new(0.5)
    };
    let path = project(dir.path(), "other", Some(&mut theirs));
    let embedding = embed_query_once(&mut Stub::new(0.5), "canary rollout").unwrap();

    search_project(&path, dir.path(), &query(Some(&embedding))).unwrap();

    let db = Database::open_readonly(&path).unwrap();
    assert_eq!(db.embedding_count().unwrap(), 1, "vectors were dropped");
    let pinned = db.pinned_attach().and_then(|p| p.embedding.clone());
    assert_eq!(pinned.unwrap().model, "other-model");
}
