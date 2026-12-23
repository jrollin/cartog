//! `cartog_search_all` with `semantic: true`, over a real client/server pair.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::ServiceExt;
use serde_json::{json, Value};
use tempfile::TempDir;

use cartog_rag::provider::EmbeddingProvider;

use crate::*;

/// Every text becomes the constant vector `value`, so distance is `|a - b|`.
struct Stub {
    value: f32,
    model: &'static str,
    fail_queries: bool,
    queries: Arc<AtomicUsize>,
}

impl Stub {
    fn new(value: f32) -> Self {
        Self {
            value,
            model: "stub-model",
            fail_queries: false,
            queries: Arc::default(),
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
        rag::EMBEDDING_DIM
    }

    fn embed_query(&mut self, text: &str) -> anyhow::Result<Vec<f32>> {
        self.queries.fetch_add(1, Ordering::SeqCst);
        anyhow::ensure!(!self.fail_queries, "provider is down");
        self.embed_document(text)
    }

    fn embed_document(&mut self, _text: &str) -> anyhow::Result<Vec<f32>> {
        Ok(vec![self.value; rag::EMBEDDING_DIM])
    }

    fn embed_documents(&mut self, texts: &[&str]) -> anyhow::Result<Vec<Vec<f32>>> {
        texts.iter().map(|t| self.embed_document(t)).collect()
    }
}

struct World {
    _dir: TempDir,
    base: PathBuf,
    registry: PathBuf,
}

impl World {
    fn new() -> Self {
        let dir = TempDir::new().unwrap();
        let base = dir.path().canonicalize().unwrap();
        let registry = base.join("projects.sqlite");
        let world = Self {
            _dir: dir,
            base,
            registry,
        };
        Database::open(world.db_of("own"), rag::EMBEDDING_DIM).unwrap();
        world
    }

    fn db_of(&self, name: &str) -> PathBuf {
        let dir = self.base.join(name).join(".cartog");
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("db.sqlite")
    }

    /// Register a one-function project; `provider: None` leaves it unembedded.
    fn project(&self, name: &str, symbols: u32, provider: Option<Stub>) {
        let path = self.db_of(name);
        let db = Database::open(&path, rag::EMBEDDING_DIM).unwrap();
        let body = format!("def {name}_canary():\n    start_canary_rollout()\n");
        let sym = cartog_core::Symbol::new(
            format!("{name}_canary"),
            cartog_core::SymbolKind::Function,
            "svc.py",
            1,
            2,
            0,
            body.len() as u32,
            None,
        );
        db.insert_symbol(&sym).unwrap();
        db.upsert_symbol_content(&sym.id, &sym.name, &body, "// File: svc.py")
            .unwrap();
        if let Some(mut provider) = provider {
            db.reconcile_embedding_fingerprint(&rag::fingerprint_of(&provider))
                .unwrap();
            rag::indexer::index_embeddings(&db, &mut provider, false, None, None).unwrap();
        }
        let mut facts =
            cartog_registry::ProjectFacts::identity_only(path, self.base.join(name).as_path());
        facts.symbol_count = Some(symbols);
        cartog_registry::record_project_at(&self.registry, &facts);
    }

    async fn client(&self, provider: Stub) -> Client {
        let mut server = CartogServer::new_with_provider(
            &self.db_of("own"),
            Box::new(provider),
            indexer::RedactionConfig::disabled(),
            indexer::WalkFilter::unrestricted(),
            Role::Primary,
        )
        .unwrap()
        .with_federated(Federation::Full);
        server.registry = Some(Arc::from(self.registry.as_path()));
        let (server_t, client_t) = tokio::io::duplex(1024 * 1024);
        tokio::spawn(async move {
            if let Ok(running) = server.serve(server_t).await {
                let _ = running.waiting().await;
            }
        });
        ().serve(client_t).await.expect("client connects")
    }
}

type Client = RunningService<RoleClient, ()>;

async fn search(client: &Client, args: Value) -> (String, Value) {
    let params = CallToolRequestParams::new("cartog_search_all")
        .with_arguments(args.as_object().cloned().unwrap());
    let result = client.call_tool(params).await.expect("call succeeds");
    let text = result.content[0].as_text().unwrap().text.clone();
    (text, result.structured_content.unwrap())
}

fn names(value: &Value) -> Vec<&str> {
    value["projects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect()
}

fn read_bytes(path: &Path) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

const QUESTION: &str = "which repo handles canary rollouts";

#[tokio::test]
async fn projects_are_grouped_and_ordered_by_similarity_after_one_embedding() {
    let world = World::new();
    // Registry order is by size, the opposite of similarity.
    world.project("far", 900, Some(Stub::new(0.9)));
    world.project("near", 1, Some(Stub::new(0.5)));
    world.project("bare", 5000, None);
    let provider = Stub::new(0.5);
    let queries = Arc::clone(&provider.queries);

    let client = world.client(provider).await;
    let (text, value) = search(&client, json!({"query": QUESTION, "semantic": true})).await;

    assert_eq!(names(&value), ["near", "far", "bare"], "{text}");
    assert_eq!(queries.load(Ordering::SeqCst), 1, "embed the query once");
    assert_eq!(value["semantic"], true);
    assert_eq!(
        value["projects"][0]["results"][0]["symbol"]["name"],
        "near_canary"
    );
    assert!(value["projects"][0].get("symbols").is_none());
    assert!(value["projects"][2]["vector_distance"].is_null());
    assert!(value["order"].as_str().unwrap().contains("heuristic"));
    assert!(text.contains("has no embeddings"), "{text}");
    assert!(text.contains("near_canary — svc.py:1"), "{text}");
    assert!(value.get("note").is_none(), "{value}");
    let hint = value["hint"].as_str().unwrap_or_default();
    assert!(hint.contains("cartog_refs"), "{value}");
}

#[tokio::test]
async fn foreign_vectors_are_skipped_with_the_reason_and_kept_on_disk() {
    let world = World::new();
    let theirs = Stub {
        model: "other-model",
        ..Stub::new(0.5)
    };
    world.project("other", 1, Some(theirs));
    let before = read_bytes(&world.db_of("other"));

    let client = world.client(Stub::new(0.5)).await;
    let (_, value) = search(&client, json!({"query": QUESTION, "semantic": true})).await;

    let reason = value["projects"][0]["keyword_only"].as_str().unwrap();
    assert!(reason.contains("stub/other-model"), "{reason}");
    assert!(value["projects"][0]["vector_distance"].is_null());
    assert_eq!(
        read_bytes(&world.db_of("other")),
        before,
        "foreign DB written"
    );
}

#[tokio::test]
async fn a_failing_provider_falls_back_to_keywords_with_a_note() {
    let world = World::new();
    world.project("near", 1, Some(Stub::new(0.5)));
    let provider = Stub {
        fail_queries: true,
        ..Stub::new(0.5)
    };

    let client = world.client(provider).await;
    let (text, value) = search(&client, json!({"query": "canary", "semantic": true})).await;

    assert_eq!(names(&value), ["near"], "{text}");
    let note = value["note"].as_str().unwrap();
    assert!(note.contains("provider is down"), "{note}");
    assert!(text.contains(note), "{text}");
    assert!(!value["order"].as_str().unwrap().contains("vector"));
}

#[tokio::test]
async fn only_ten_projects_are_shown_and_the_budget_keeps_the_best() {
    let world = World::new();
    for i in 0..13u8 {
        world.project(
            &format!("p{i:02}"),
            1,
            Some(Stub::new(0.5 + f32::from(i) / 100.0)),
        );
    }

    let client = world.client(Stub::new(0.5)).await;
    let (text, value) = search(&client, json!({"query": QUESTION, "semantic": true})).await;

    assert_eq!(value["queried"], 13);
    assert_eq!(value["more_projects"], 3);
    assert_eq!(value["more_project_names"], json!(["p10", "p11", "p12"]));
    assert!(text.contains("3 more project(s) had weaker"), "{text}");
    let omitted = value["omitted_by_budget"].as_u64().unwrap_or(0) as usize;
    let best: Vec<String> = (0..10 - omitted).map(|i| format!("p{i:02}")).collect();
    assert_eq!(names(&value), best);
    assert!(serde_json::to_string_pretty(&value).unwrap().len() <= mcp_max_bytes());
}

#[tokio::test]
async fn without_semantic_the_answer_is_the_name_search_and_embeds_nothing() {
    let world = World::new();
    world.project("near", 1, Some(Stub::new(0.5)));
    let provider = Stub::new(0.5);
    let queries = Arc::clone(&provider.queries);
    let client = world.client(provider).await;

    for args in [
        json!({"query": "near_can"}),
        json!({"query": "near_can", "semantic": false}),
    ] {
        let (text, value) = search(&client, args).await;
        assert!(text.starts_with("1 match(es) for 'near_can'"), "{text}");
        let project = value["projects"][0].as_object().unwrap();
        let mut keys: Vec<_> = project.keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["db_path", "name", "root", "symbols"]);
        let mut top: Vec<_> = value
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        top.sort_unstable();
        assert_eq!(top, ["hint", "projects", "queried", "registry_available"]);
    }
    assert_eq!(queries.load(Ordering::SeqCst), 0);
}

#[test]
fn budget_trimming_drops_the_weakest_projects_and_keeps_both_halves_under_the_cap() {
    use crate::tools::search::assemble_into;
    use crate::types::{ProjectMatches, SearchAllResult};

    let result = rag::search::SearchResult {
        symbol: cartog_core::Symbol::new(
            "f",
            cartog_core::SymbolKind::Function,
            "a.py",
            1,
            2,
            0,
            1,
            None,
        ),
        content: Some("x".repeat(3000)),
        rrf_score: 0.0,
        rerank_score: None,
        sources: Vec::new(),
    };
    let projects: Vec<ProjectMatches> = (0..10)
        .map(|i| ProjectMatches {
            name: format!("rank-{i}"),
            results: vec![result.clone(); 3],
            ..Default::default()
        })
        .collect();
    let base = SearchAllResult {
        semantic: true,
        order: Some("heuristic".into()),
        ..Default::default()
    };

    let trimmed = assemble_into(base, projects, Vec::new(), Vec::new(), 10);

    let kept = trimmed.projects.len();
    assert!(kept > 0 && trimmed.omitted_by_budget > 0, "kept {kept}");
    assert_eq!(trimmed.projects[0].name, "rank-0");
    assert_eq!(trimmed.omitted_projects[0], format!("rank-{kept}"));
    assert!(serde_json::to_string_pretty(&trimmed).unwrap().len() <= mcp_max_bytes());
    let text = crate::tools::search::render_search_all(&trimmed, "q", Federation::Full);
    assert!(text.len() <= mcp_max_bytes(), "text {}", text.len());
}
