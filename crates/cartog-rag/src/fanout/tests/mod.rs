//! Fan-out tests, split by concern.

use std::path::{Path, PathBuf};

use anyhow::Result;
use cartog_core::{Symbol, SymbolKind};
use cartog_db::Database;

use crate::provider::EmbeddingProvider;

mod order;
mod project;

/// Embeds every text as a fixed direction and counts query embeddings.
pub(super) struct Stub {
    pub(super) value: f32,
    pub(super) model: &'static str,
    pub(super) queries: usize,
}

impl Stub {
    pub(super) fn new(value: f32) -> Self {
        Self {
            value,
            model: "stub-model",
            queries: 0,
        }
    }
}

impl EmbeddingProvider for Stub {
    fn name(&self) -> &str {
        "stub"
    }

    fn model_id(&self) -> &str {
        self.model
    }

    fn dimension(&self) -> usize {
        crate::EMBEDDING_DIM
    }

    fn embed_query(&mut self, text: &str) -> Result<Vec<f32>> {
        self.queries += 1;
        self.embed_document(text)
    }

    fn embed_document(&mut self, _text: &str) -> Result<Vec<f32>> {
        Ok(vec![self.value; crate::EMBEDDING_DIM])
    }

    fn embed_documents(&mut self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        texts.iter().map(|t| self.embed_document(t)).collect()
    }
}

/// A one-function project; `provider: None` leaves it unembedded.
pub(super) fn project(root: &Path, name: &str, provider: Option<&mut Stub>) -> PathBuf {
    let path = root.join(format!("{name}.sqlite"));
    let db = Database::open(&path, crate::EMBEDDING_DIM).unwrap();
    let body = format!("def {name}():\n    roll_out_canary()\n    return 1\n");
    let sym = Symbol::new(
        name,
        SymbolKind::Function,
        "svc.py",
        1,
        3,
        0,
        body.len() as u32,
        None,
    );
    db.insert_symbol(&sym).unwrap();
    db.upsert_symbol_content(&sym.id, name, &body, "// File: svc.py")
        .unwrap();
    if let Some(provider) = provider {
        db.reconcile_embedding_fingerprint(&crate::fingerprint_of(provider))
            .unwrap();
        crate::indexer::index_embeddings(&db, provider, false, None, None).unwrap();
    }
    path
}
