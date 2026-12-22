//! Whether a database's vectors can be compared with a query's.

use std::path::Path;

use anyhow::{Context, Result};
use cartog_db::{Database, EmbeddingFingerprint};

/// `provider/model (Nd)`.
#[must_use]
pub fn fingerprint_label(f: &EmbeddingFingerprint) -> String {
    format!("{}/{} ({}d)", f.provider, f.model, f.dimension)
}

/// Why a database is searched by keywords only.
#[derive(Debug)]
pub enum VectorMismatch {
    NoEmbeddings,
    OtherModel {
        theirs: EmbeddingFingerprint,
        mine: EmbeddingFingerprint,
    },
    Unrecorded,
}

impl VectorMismatch {
    /// `searcher` names who embeds the query, e.g. "this server".
    #[must_use]
    pub fn reason(&self, root: &Path, searcher: &str) -> String {
        match self {
            Self::NoEmbeddings => format!(
                "it has no embeddings (run `cartog rag index .` in {} to add them)",
                root.display()
            ),
            Self::OtherModel { theirs, mine } => format!(
                "its embeddings were built with {}, {searcher} uses {}, and vectors from \
                 different models are not comparable",
                fingerprint_label(theirs),
                fingerprint_label(mine)
            ),
            Self::Unrecorded => "it does not record which model built its embeddings".to_string(),
        }
    }
}

/// `None` when `db`'s vectors match `mine`. Read-only: reconciling would drop them.
///
/// # Errors
/// Fails when the embeddings cannot be counted.
pub fn vector_mismatch(
    db: &Database,
    mine: &EmbeddingFingerprint,
) -> Result<Option<VectorMismatch>> {
    let count = db
        .embedding_count()
        .context("counting the project's embeddings failed")?;
    if count == 0 {
        return Ok(Some(VectorMismatch::NoEmbeddings));
    }
    Ok(
        match db.pinned_attach().and_then(|p| p.embedding.as_ref()) {
            Some(theirs) if theirs == mine => None,
            Some(theirs) => Some(VectorMismatch::OtherModel {
                theirs: theirs.clone(),
                mine: mine.clone(),
            }),
            None => Some(VectorMismatch::Unrecorded),
        },
    )
}
