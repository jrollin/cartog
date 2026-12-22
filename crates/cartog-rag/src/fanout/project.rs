//! One project's share of the fan-out.

use std::path::Path;

use anyhow::{Context, Result};
use cartog_db::{Database, EmbeddingFingerprint};

use super::vectors::vector_mismatch;
use crate::provider::EmbeddingProvider;
use crate::search::{hybrid_search_precomputed, KindFilter, SearchResult, SearchTuning};

/// The query, embedded once for every project.
#[derive(Debug)]
pub struct QueryEmbedding {
    pub vector: Vec<f32>,
    pub fingerprint: EmbeddingFingerprint,
}

/// # Errors
/// Fails when the provider cannot embed the query.
pub fn embed_query_once(
    provider: &mut dyn EmbeddingProvider,
    query: &str,
) -> Result<QueryEmbedding> {
    Ok(QueryEmbedding {
        vector: provider
            .embed_query(query)
            .context("embedding the query failed")?,
        fingerprint: crate::fingerprint_of(provider),
    })
}

/// The note for a fan-out that has no query vector.
#[must_use]
pub fn unembedded_note(error: &anyhow::Error) -> String {
    format!("Keyword-only search in every project: the query could not be embedded ({error:#}).")
}

/// What every project is asked.
#[derive(Debug)]
pub struct FanoutQuery<'a> {
    pub text: &'a str,
    /// `None` searches every project by keywords only.
    pub embedding: Option<&'a QueryEmbedding>,
    /// Results per project.
    pub limit: u32,
    pub kind: KindFilter,
    pub tuning: SearchTuning,
    /// Who embedded the query, for mismatch reasons.
    pub searcher: &'a str,
}

/// One project's answer.
#[derive(Debug)]
pub struct ProjectSearch {
    pub results: Vec<SearchResult>,
    /// Closest vector hit, lower is closer; `None` without comparable vectors.
    pub distance: Option<f64>,
    /// Why this project's vectors were not used.
    pub keyword_only: Option<String>,
}

/// Search one foreign database, opened read-only and never reconciled. No re-ranking:
/// a cross-encoder pass per project would dominate the fan-out.
///
/// # Errors
/// Fails when the database cannot be opened or queried.
pub fn search_project(
    db_path: &Path,
    root: &Path,
    query: &FanoutQuery<'_>,
) -> Result<ProjectSearch> {
    let db = Database::open_readonly(db_path)?;
    let mut vector = None;
    let mut keyword_only = None;
    if let Some(embedding) = query.embedding {
        match vector_mismatch(&db, &embedding.fingerprint)? {
            None => vector = Some(embedding.vector.as_slice()),
            Some(why) => keyword_only = Some(why.reason(root, query.searcher)),
        }
    }
    let found = hybrid_search_precomputed(
        &db,
        query.text,
        query.limit,
        query.kind.clone(),
        vector,
        &query.tuning,
    )?;
    Ok(ProjectSearch {
        results: found.result.results,
        distance: found.best_distance,
        keyword_only,
    })
}
