//! Semantic search over several projects: fan out, never merge.
//!
//! Shared by `cartog rag search --all` and `cartog_search_all`. Callers pick the
//! projects; this searches each one read-only and orders the projects.

mod order;
mod project;
mod vectors;

pub use order::{order_note, rank, Ranked, SHOWN_PROJECTS};
pub use project::{
    embed_query_once, search_project, unembedded_note, FanoutQuery, ProjectSearch, QueryEmbedding,
};
pub use vectors::{fingerprint_label, vector_mismatch, VectorMismatch};

#[cfg(test)]
mod tests;
