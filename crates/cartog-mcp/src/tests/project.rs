//! The `project` argument, over a real client/server pair.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rmcp::model::CallToolRequestParams;
use rmcp::service::{RoleClient, RunningService};
use rmcp::ServiceExt;
use serde_json::{json, Value};
use tempfile::TempDir;

use super::test_provider;
use crate::*;

const DAY: i64 = 86_400;

fn now() -> i64 {
    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
    since.expect("clock after epoch").as_secs() as i64
}

fn db_of(root: &Path) -> PathBuf {
    root.join(".cartog/db.sqlite")
}

/// Index a small package whose symbol names are prefixed with `tag`, embeddings included.
fn index_project(root: &Path, tag: &str) {
    std::fs::create_dir_all(root.join(".cartog")).unwrap();
    std::fs::write(
        root.join("svc.py"),
        format!(
            "def {tag}_charge():\n    total = 0\n    for item in range(10):\n        total += item\n    return total\n\n\nclass {tag}Base:\n    pass\n\n\n\
             class {tag}Invoice({tag}Base):\n    pass\n"
        ),
    )
    .unwrap();
    std::fs::write(
        root.join("app.py"),
        format!(
            "from svc import {tag}_charge\n\n\ndef {tag}_checkout():\n    return {tag}_charge()\n"
        ),
    )
    .unwrap();
    let db = Database::open(db_of(root), rag::EMBEDDING_DIM).unwrap();
    indexer::index_directory(
        &db,
        root,
        true,
        false,
        None,
        None,
        indexer::RedactionConfig::default(),
        &std::collections::HashMap::new(),
        &indexer::WalkFilter::unrestricted(),
    )
    .unwrap();
    let mut provider = test_provider();
    db.reconcile_embedding_fingerprint(&rag::fingerprint_of(provider.as_ref()))
        .unwrap();
    rag::indexer::index_embeddings(&db, provider.as_mut(), false, None, None).unwrap();
}

fn register(registry: &Path, root: &Path, last_indexed: Option<i64>) {
    let mut facts = cartog_registry::ProjectFacts::identity_only(db_of(root), root);
    facts.last_indexed = last_indexed;
    facts.symbol_count = Some(5);
    cartog_registry::record_project_at(registry, &facts);
}

/// `own` (the served project), `billing`, `mono` + `mono/nested`, two `api`
/// folders, and an indexed but unregistered `stray`.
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
        for (folder, tag) in [
            ("own", "own"),
            ("billing", "billing"),
            ("mono", "mono"),
            ("mono/nested", "nested"),
            ("team1/api", "one"),
            ("team2/api", "two"),
        ] {
            index_project(&base.join(folder), tag);
            register(&registry, &base.join(folder), Some(now()));
        }
        index_project(&base.join("stray"), "stray");
        Self {
            _dir: dir,
            base,
            registry,
        }
    }

    fn path(&self, rel: &str) -> String {
        self.base.join(rel).to_string_lossy().into_owned()
    }

    fn server(&self, federated: bool) -> CartogServer {
        let mut server = CartogServer::new_with_provider(
            &db_of(&self.base.join("own")),
            test_provider(),
            indexer::RedactionConfig::disabled(),
            indexer::WalkFilter::unrestricted(),
            Role::Primary,
        )
        .unwrap()
        .with_federated(if federated {
            Federation::Full
        } else {
            Federation::Off
        });
        server.registry = Some(Arc::from(self.registry.as_path()));
        server.cwd = Arc::from(self.base.as_path());
        server
    }

    /// A client of a server launched in its own project, the usual layout.
    async fn client_in_own(&self, federated: bool) -> Client {
        let mut server = self.server(federated);
        server.cwd = Arc::from(self.base.join("own"));
        connect(server).await
    }

    async fn client(&self, federated: bool) -> Client {
        connect(self.server(federated)).await
    }
}

type Client = RunningService<RoleClient, ()>;

async fn connect(server: CartogServer) -> Client {
    let (server_t, client_t) = tokio::io::duplex(1024 * 1024);
    tokio::spawn(async move {
        if let Ok(running) = server.serve(server_t).await {
            let _ = running.waiting().await;
        }
    });
    ().serve(client_t).await.expect("client connects")
}

/// `(text, structuredContent)` on success, the error message otherwise.
async fn call(client: &Client, tool: &str, args: Value) -> Result<(String, Value), String> {
    let params = CallToolRequestParams::new(tool.to_string())
        .with_arguments(args.as_object().cloned().unwrap_or_default());
    let result = client.call_tool(params).await.map_err(|e| e.to_string())?;
    let text = result.content[0]
        .as_text()
        .expect("text block")
        .text
        .clone();
    Ok((text, result.structured_content.unwrap_or_default()))
}

async fn outline_of(client: &Client, project: &str) -> Result<(String, Value), String> {
    call(
        client,
        "cartog_outline",
        json!({"project": project, "file": "svc.py"}),
    )
    .await
}

/// The symbol tag of the project that answered `project`.
async fn assert_resolves(client: &Client, project: &str, tag: &str) {
    let (text, _) = outline_of(client, project)
        .await
        .unwrap_or_else(|e| panic!("{project}: {e}"));
    assert!(
        text.contains(&format!("\"{tag}_charge\"")),
        "{project} must answer from {tag}: {text}"
    );
}

#[tokio::test]
async fn project_resolves_by_path_name_db_path_and_id() {
    let world = World::new();
    let client = world.client(true).await;
    let listing = cartog_registry::list_projects_at(&world.registry, None, 0);
    let id = listing
        .projects
        .iter()
        .find(|r| r.name == "billing")
        .map(|r| r.id.clone())
        .unwrap();

    for arg in [
        world.path("billing"),
        world.path("billing/svc.py"),
        world.path("billing/not/yet/there"),
        "./billing".to_string(),
        "billing".to_string(),
        "BILLING".to_string(),
        world.path("billing/.cartog/db.sqlite"),
        id,
    ] {
        assert_resolves(&client, &arg, "billing").await;
    }
    assert_resolves(&client, "team1/api", "one").await;
}

#[tokio::test]
async fn the_longest_registered_root_wins() {
    let world = World::new();
    let client = world.client(true).await;

    assert_resolves(&client, &world.path("mono/nested/svc.py"), "nested").await;
    assert_resolves(&client, &world.path("mono/svc.py"), "mono").await;
}

#[tokio::test]
async fn an_ambiguous_name_lists_the_matching_roots() {
    let world = World::new();
    let client = world.client(true).await;

    let err = outline_of(&client, "api").await.unwrap_err();

    assert!(err.contains("'api' matches 2 indexed projects"), "{err}");
    assert!(err.contains(&world.path("team1/api")), "{err}");
    assert!(err.contains(&world.path("team2/api")), "{err}");
}

#[tokio::test]
async fn an_unknown_name_suggests_projects() {
    let world = World::new();
    let client = world.client(true).await;

    let err = outline_of(&client, "bill").await.unwrap_err();

    assert!(err.contains("no indexed project matches 'bill'"), "{err}");
    assert!(err.contains("Available: billing, "), "{err}");
    assert!(err.contains("and 1 more"), "{err}");
    assert!(err.contains("cartog_list_projects"), "{err}");
}

#[tokio::test]
async fn an_unregistered_database_is_never_opened() {
    let world = World::new();
    let client = world.client(true).await;

    for arg in [world.path("stray"), world.path("stray/.cartog/db.sqlite")] {
        let err = outline_of(&client, &arg).await.unwrap_err();
        assert!(err.contains("no indexed project contains"), "{err}");
    }
}

#[tokio::test]
async fn a_non_federated_server_hides_and_refuses_project() {
    let world = World::new();
    let client = world.client(false).await;

    let tools = client.list_tools(None).await.unwrap().tools;
    for tool in &tools {
        let shown = serde_json::to_value(&*tool.input_schema).unwrap();
        assert!(shown["properties"]["project"].is_null(), "{}", tool.name);
        let output = serde_json::to_value(&tool.output_schema).unwrap();
        assert!(output["properties"]["project"].is_null(), "{}", tool.name);
    }
    let stats = tools.iter().find(|t| t.name == "cartog_stats").unwrap();
    assert!(!stats.input_schema.contains_key("properties"));
    let err = outline_of(&client, "billing").await.unwrap_err();
    assert!(
        err.contains("`project` needs cross-project access"),
        "{err}"
    );
    assert!(err.contains("cartog serve --federated"), "{err}");
}

#[tokio::test]
async fn a_names_only_server_refuses_project() {
    let world = World::new();
    let client = connect(world.server(false).with_federated(Federation::Names)).await;

    let err = outline_of(&client, "billing").await.unwrap_err();

    assert!(err.contains("cartog serve --federated"), "{err}");
    assert!(!err.contains("billing_charge"), "{err}");
}

const READ_TOOLS: usize = 13;

#[tokio::test]
async fn exactly_the_thirteen_read_tools_take_project_when_federated() {
    let world = World::new();
    let client = world.client(true).await;

    let tools = client.list_tools(None).await.unwrap().tools;
    let taking: Vec<&str> = tools
        .iter()
        .filter(|t| {
            let shown = serde_json::to_value(&*t.input_schema).unwrap();
            !shown["properties"]["project"].is_null()
        })
        .map(|t| t.name.as_ref())
        .collect();

    assert_eq!(taking.len(), READ_TOOLS, "{taking:?}");
    for writer in [
        "cartog_index",
        "cartog_rag_index",
        "cartog_update",
        "cartog_list_projects",
        "cartog_search_all",
    ] {
        assert!(!taking.contains(&writer), "{writer}");
    }
}

#[tokio::test]
async fn only_the_entry_points_load_upfront() {
    let world = World::new();
    for (federated, expected) in [
        (
            false,
            vec!["cartog_context", "cartog_refs", "cartog_search"],
        ),
        (
            true,
            vec![
                "cartog_context",
                "cartog_refs",
                "cartog_search",
                "cartog_search_all",
            ],
        ),
    ] {
        let client = world.client(federated).await;
        let mut upfront: Vec<String> = client
            .list_tools(None)
            .await
            .unwrap()
            .tools
            .iter()
            .filter(|t| {
                let meta = serde_json::to_value(&t.meta).unwrap();
                meta["anthropic/alwaysLoad"] == json!(true)
            })
            .map(|t| t.name.to_string())
            .collect();
        upfront.sort();
        assert_eq!(upfront, expected);
    }
}

fn git_init(root: &Path) {
    let status = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .status()
        .expect("git runs");
    assert!(status.success());
}

/// Every read tool with arguments only `billing` can answer, and the expected proof.
fn read_calls() -> [(&'static str, Value, &'static str); READ_TOOLS] {
    [
        (
            "cartog_search",
            json!({"query": "billing"}),
            "billing_charge",
        ),
        ("cartog_map", json!({}), "billing_checkout"),
        ("cartog_changes", json!({}), "billing_charge"),
        ("cartog_stats", json!({}), "num_symbols"),
        (
            "cartog_outline",
            json!({"file": "svc.py"}),
            "billingInvoice",
        ),
        (
            "cartog_refs",
            json!({"name": "billing_charge"}),
            "billing_checkout",
        ),
        (
            "cartog_callees",
            json!({"name": "billing_checkout"}),
            "billing_charge",
        ),
        (
            "cartog_impact",
            json!({"name": "billing_charge"}),
            "billing_checkout",
        ),
        (
            "cartog_trace",
            json!({"from": "billing_checkout", "to": "billing_charge"}),
            "return billing_charge()",
        ),
        (
            "cartog_hierarchy",
            json!({"name": "billingInvoice"}),
            "billingBase",
        ),
        ("cartog_deps", json!({"file": "app.py"}), "billing_charge"),
        (
            "cartog_rag_search",
            json!({"query": "billing_charge"}),
            "billing_charge",
        ),
        (
            "cartog_context",
            json!({"task": "billing_charge"}),
            "billing_charge",
        ),
    ]
}

/// Database and WAL bytes, and the database's mtime. An absent WAL holds nothing.
fn disk_state(root: &Path) -> (Vec<u8>, Vec<u8>, SystemTime) {
    let db = db_of(root);
    (
        std::fs::read(&db).unwrap(),
        std::fs::read(db.with_extension("sqlite-wal")).unwrap_or_default(),
        std::fs::metadata(&db).unwrap().modified().unwrap(),
    )
}

#[tokio::test]
async fn every_read_tool_answers_from_the_named_project_without_writing_to_it() {
    let world = World::new();
    let billing = world.base.join("billing");
    git_init(&billing);
    let client = world.client(true).await;
    let before = disk_state(&billing);
    let header = format!("Project billing ({}): ", billing.display());

    for (tool, mut args, proof) in read_calls() {
        args["project"] = json!("billing");
        let (text, structured) = call(&client, tool, args)
            .await
            .unwrap_or_else(|e| panic!("{tool}: {e}"));

        assert!(text.starts_with(&header), "{tool}: {text}");
        assert!(text.contains(proof), "{tool} lacks {proof}: {text}");
        assert_eq!(structured["project"]["name"], "billing", "{tool}");
    }

    assert!(disk_state(&billing) == before, "the foreign index changed");
}

#[tokio::test]
async fn without_project_or_naming_itself_the_current_project_answers_unchanged() {
    let world = World::new();
    let client = world.client(true).await;
    let plain = call(&client, "cartog_refs", json!({"name": "own_charge"}))
        .await
        .unwrap();

    for own in ["own".to_string(), world.path("own/svc.py")] {
        let named = call(
            &client,
            "cartog_refs",
            json!({"name": "own_charge", "project": own}),
        )
        .await
        .unwrap();
        assert_eq!(named, plain);
    }
    assert!(plain.0.contains("own_checkout"), "{}", plain.0);
    assert!(!plain.0.starts_with("Project "), "{}", plain.0);
    assert!(plain.1["project"].is_null());
}

#[tokio::test]
async fn foreign_stats_omit_this_servers_fields() {
    let world = World::new();
    let client = world.client(true).await;

    let (text, structured) = call(&client, "cartog_stats", json!({"project": "billing"}))
        .await
        .unwrap();

    assert!(structured["role"].is_null(), "{structured}");
    assert!(structured["watcher_active"].is_null());
    assert!(!text.contains("watcher_active"), "{text}");
    let (_, own) = call(&client, "cartog_stats", json!({})).await.unwrap();
    assert_eq!(own["role"], "primary");
}

#[tokio::test]
async fn absolute_and_relative_file_arguments_reach_the_same_symbols() {
    let world = World::new();
    let client = world.client_in_own(true).await;

    for (project, tag) in [(Value::Null, "own"), (json!("billing"), "billing")] {
        let root = world.path(tag);
        for file in [
            "svc.py".to_string(),
            "./svc.py".to_string(),
            format!("{root}/svc.py"),
        ] {
            let proof = format!("{tag}_charge");
            for (tool, args) in [
                ("cartog_outline", json!({"file": file})),
                ("cartog_search", json!({"query": tag, "file": file})),
            ] {
                let mut args = args;
                args["project"] = project.clone();
                let (text, _) = call(&client, tool, args).await.unwrap();
                assert!(text.contains(&proof), "{tool} {file}: {text}");
            }
            let app = file.replace("svc.py", "app.py");
            let args = json!({"project": project, "file": app});
            let (text, _) = call(&client, "cartog_deps", args).await.unwrap();
            assert!(text.contains(&proof), "deps {app}: {text}");
        }
    }
}

#[tokio::test]
async fn a_path_outside_the_project_names_its_owner_instead_of_returning_nothing() {
    let world = World::new();
    let file = json!({"file": world.path("billing/svc.py")});

    let federated = world.client_in_own(true).await;
    let err = call(&federated, "cartog_outline", file.clone())
        .await
        .unwrap_err();
    assert!(err.contains("is outside the project directory"), "{err}");
    assert!(err.contains("belongs to project 'billing'"), "{err}");

    let plain = world.client_in_own(false).await;
    let err = call(&plain, "cartog_outline", file).await.unwrap_err();
    assert!(err.contains("is outside the project directory"), "{err}");
    assert!(!err.contains("billing'"), "{err}");

    let escape = json!({"file": "../billing/svc.py"});
    let err = call(&plain, "cartog_deps", escape).await.unwrap_err();
    assert!(err.contains("is outside the project directory"), "{err}");
}

fn edit_metadata(world: &World, project: &str, key: &str, value: &str) {
    let db = Database::open(db_of(&world.base.join(project)), rag::EMBEDDING_DIM).unwrap();
    db.set_metadata(key, value).unwrap();
}

#[tokio::test]
async fn vectors_from_another_model_are_not_searched() {
    let world = World::new();
    edit_metadata(&world, "mono", "embedding_model", "other-model");
    let client = world.client(true).await;
    let search = |project: &str| json!({"project": project, "query": "charge"});

    let (same, structured) = call(&client, "cartog_rag_search", search("billing"))
        .await
        .unwrap();
    assert!(structured["vec_count"].as_u64() > Some(0), "{same}");
    assert!(!same.contains("Keyword-only"), "{same}");

    let (other, structured) = call(&client, "cartog_rag_search", search("mono"))
        .await
        .unwrap();
    assert_eq!(structured["vec_count"], 0, "{other}");
    assert!(other.contains("mono_charge"), "{other}");
    assert!(
        other.contains("Keyword-only search: its embeddings were built with mock/other-model"),
        "{other}"
    );
    assert!(structured["project"]["note"].is_string());

    let task = json!({"project": "mono", "task": "charge"});
    let (context, _) = call(&client, "cartog_context", task).await.unwrap();
    assert!(context.contains("Keyword-only search"), "{context}");
    // Never reconciled: the foreign vectors are still there.
    let db = Database::open_readonly(db_of(&world.base.join("mono"))).unwrap();
    assert!(db.embedding_count().unwrap() > 0);
}

#[tokio::test]
async fn an_unreadable_foreign_index_is_a_tool_error_naming_the_fix() {
    let world = World::new();
    edit_metadata(&world, "billing", "schema_version", "1");
    edit_metadata(&world, "mono", "schema_version", "999");
    std::fs::remove_file(db_of(&world.base.join("team1/api"))).unwrap();
    let client = world.client(true).await;

    let older = outline_of(&client, "billing").await.unwrap_err();
    assert!(older.contains("schema"), "{older}");
    assert!(older.contains("run `cartog index .` in"), "{older}");

    let newer = outline_of(&client, "mono").await.unwrap_err();
    assert!(newer.contains("update this server's cartog"), "{newer}");

    let gone = outline_of(&client, &world.path("team1/api"))
        .await
        .unwrap_err();
    assert!(gone.contains("is gone"), "{gone}");
}

#[tokio::test]
async fn only_an_index_older_than_a_day_reports_its_age() {
    let world = World::new();
    register(
        &world.registry,
        &world.base.join("billing"),
        Some(now() - 3 * DAY),
    );
    let client = world.client(true).await;

    let (old, old_value) = outline_of(&client, "billing").await.unwrap();
    let (fresh, fresh_value) = outline_of(&client, "mono").await.unwrap();

    assert!(old.contains("Last indexed 3 day(s) ago."), "{old}");
    assert!(!fresh.contains("Last indexed"), "{fresh}");
    assert_eq!(old_value["project"]["days_since_indexed"], 3);
    assert!(fresh_value["project"].get("days_since_indexed").is_none());
}

#[tokio::test]
async fn an_empty_foreign_index_says_where_to_index() {
    let world = World::new();
    let empty = world.base.join("empty");
    std::fs::create_dir_all(empty.join(".cartog")).unwrap();
    drop(Database::open(db_of(&empty), rag::EMBEDDING_DIM).unwrap());
    register(&world.registry, &empty, None);
    let client = world.client(true).await;
    let expected = format!("Run `cartog index .` in {}.", empty.display());

    for tool in ["cartog_outline", "cartog_stats"] {
        let mut args = json!({"project": "empty"});
        if tool == "cartog_outline" {
            args["file"] = json!("svc.py");
        }
        let (text, structured) = call(&client, tool, args).await.unwrap();
        assert!(text.contains(&expected), "{tool}: {text}");
        let hint = structured["hint"].as_str().unwrap_or_default();
        assert!(hint.contains(&expected), "{tool}: {structured}");
    }
}

#[tokio::test]
async fn a_server_with_no_index_of_its_own_can_still_query_a_project() {
    let world = World::new();
    let mut server = CartogServer::new_degraded_for_tests(
        test_provider(),
        indexer::RedactionConfig::disabled(),
        indexer::WalkFilter::unrestricted(),
    )
    .unwrap()
    .with_federated(Federation::Full);
    server.registry = Some(Arc::from(world.registry.as_path()));
    let client = connect(server).await;

    assert_resolves(&client, &world.path("billing"), "billing").await;
}

#[tokio::test]
async fn a_degraded_server_reads_its_own_project_from_disk_once_built() {
    let world = World::new();
    let mut server = CartogServer::new_degraded_for_tests(
        test_provider(),
        indexer::RedactionConfig::disabled(),
        indexer::WalkFilter::unrestricted(),
    )
    .unwrap()
    .with_federated(Federation::Full);
    server.registry = Some(Arc::from(world.registry.as_path()));
    server.db_path = Arc::from(db_of(&world.base.join("own")));
    let client = connect(server).await;

    assert_resolves(&client, &world.path("own"), "own").await;
}

#[tokio::test]
async fn an_unindexed_launch_folder_names_the_project_owning_a_file() {
    let world = World::new();
    let mut server = CartogServer::new_degraded_for_tests(
        test_provider(),
        indexer::RedactionConfig::disabled(),
        indexer::WalkFilter::unrestricted(),
    )
    .unwrap()
    .with_federated(Federation::Full);
    server.registry = Some(Arc::from(world.registry.as_path()));
    server.cwd = Arc::from(world.base.as_path());
    let client = connect(server).await;
    let file = json!({"file": world.path("billing/svc.py")});

    let err = call(&client, "cartog_outline", file).await.unwrap_err();

    assert!(err.contains("not in this server's index"), "{err}");
    assert!(err.contains("belongs to project 'billing'"), "{err}");
}

#[tokio::test]
async fn the_watcher_banner_is_not_shown_on_another_projects_answer() {
    let world = World::new();
    let server = world.server(true);
    let pending = cartog_watch::StaleState::new();
    pending.note_change();
    *server.stale.lock().unwrap() = Some(pending);
    server
        .watcher_active
        .store(true, std::sync::atomic::Ordering::Release);
    let client = connect(server).await;
    let banner = "the index is catching up";

    let (own, own_value) = call(&client, "cartog_map", json!({})).await.unwrap();
    let args = json!({"project": "billing"});
    let (foreign, foreign_value) = call(&client, "cartog_map", args).await.unwrap();

    assert!(own.contains(banner), "{own}");
    assert!(!foreign.contains(banner), "{foreign}");
    let warning = own_value["warning"].as_str().unwrap_or_default();
    assert!(warning.contains(banner), "{own_value}");
    assert!(foreign_value.get("warning").is_none(), "{foreign_value}");
}

#[test]
fn a_hop_body_is_never_read_from_outside_the_project_root() {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap().join("repo");
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(dir.path().join("secret.txt"), "TOP SECRET").unwrap();
    let db = Database::open_memory().unwrap();
    let symbol = cartog_core::Symbol::new(
        "leak",
        cartog_core::SymbolKind::Function,
        "../secret.txt",
        1,
        1,
        0,
        10,
        None,
    );
    db.insert_symbol(&symbol).unwrap();

    assert_eq!(trace_hop_body(&db, &root, &symbol.id), None);
}

/// Git in a throwaway repository, blind to the developer's own configuration.
#[cfg(unix)]
fn git(repo: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(repo)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// Another repository's config names programs; reading its changes runs none of them.
#[cfg(unix)]
#[tokio::test]
async fn foreign_changes_run_no_repository_program_and_leave_its_index_alone() {
    use std::os::unix::fs::PermissionsExt;
    let world = World::new();
    let repo = world.base.join("billing");
    git(&repo, &["init", "-q"]);
    git(&repo, &["add", "svc.py"]);
    git(&repo, &["commit", "-qm", "one"]);
    git(&repo, &["add", "app.py"]);
    let ran = world.base.join("ran");
    let program = world.base.join("program.sh");
    std::fs::write(
        &program,
        format!("#!/bin/sh\ntouch '{}'\ncat\n", ran.display()),
    )
    .unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::copy(&program, repo.join(".git/hooks/post-index-change")).unwrap();
    git(
        &repo,
        &["config", "filter.x.clean", program.to_str().unwrap()],
    );
    std::fs::write(repo.join(".gitattributes"), "*.py filter=x\n").unwrap();
    let svc = std::fs::read_to_string(repo.join("svc.py")).unwrap();
    std::fs::write(repo.join("svc.py"), format!("{svc}\n# unstaged\n")).unwrap();
    let index = repo.join(".git/index");
    let state = || {
        (
            std::fs::read(&index).unwrap(),
            index.metadata().unwrap().modified().unwrap(),
        )
    };
    let before = state();
    let client = world.client(true).await;

    let (text, structured) = call(&client, "cartog_changes", json!({"project": "billing"}))
        .await
        .unwrap();

    assert!(!ran.exists(), "a repository program ran");
    assert!(state() == before, ".git/index was rewritten");
    let files = structured["changed_files"].to_string();
    assert!(
        files.contains("svc.py") && files.contains("app.py"),
        "{files}"
    );
    assert!(text.contains("Unstaged edits"), "{text}");
}

const CALLER: &str = "def top():\n    return leaf()\n\n\ndef leaf():\n    return 1\n";

/// Index `root` into `db`, without embeddings.
fn index_into(db: &Path, root: &Path) {
    std::fs::create_dir_all(db.parent().unwrap()).unwrap();
    let db = Database::open(db, rag::EMBEDDING_DIM).unwrap();
    indexer::index_directory(
        &db,
        root,
        true,
        false,
        None,
        None,
        indexer::RedactionConfig::default(),
        &std::collections::HashMap::new(),
        &indexer::WalkFilter::unrestricted(),
    )
    .unwrap();
}

/// A server launched in `cwd` over the database `db`.
async fn launched(db: &Path, cwd: &Path) -> Client {
    let mut server = CartogServer::new_with_provider(
        db,
        test_provider(),
        indexer::RedactionConfig::disabled(),
        indexer::WalkFilter::unrestricted(),
        Role::Primary,
    )
    .unwrap();
    server.cwd = Arc::from(cwd);
    connect(server).await
}

async fn trace_top(client: &Client) -> String {
    let (_, structured) = call(client, "cartog_trace", json!({"from": "top", "to": "leaf"}))
        .await
        .unwrap();
    structured.to_string()
}

/// `repo/pkg` was indexed and served; `repo/a.py` is someone else's code.
#[tokio::test]
async fn a_server_launched_in_a_subfolder_reads_source_from_that_folder() {
    let dir = TempDir::new().unwrap();
    let repo = dir.path().canonicalize().unwrap();
    let (pkg, db) = (repo.join("pkg"), db_of(&repo));
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("a.py"), CALLER).unwrap();
    std::fs::write(repo.join("a.py"), CALLER.replace("top", "zzz")).unwrap();
    index_into(&db, &pkg);

    let got = trace_top(&launched(&db, &pkg).await).await;

    assert!(got.contains("def top"), "{got}");
    assert!(!got.contains("def zzz"), "{got}");
}

/// `[database] path` may point into another checkout; only the index lives there.
#[tokio::test]
async fn a_database_kept_in_another_repository_does_not_move_source_reads_there() {
    let dir = TempDir::new().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let (mine, other) = (base.join("mine"), base.join("other"));
    std::fs::create_dir_all(&mine).unwrap();
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(mine.join("a.py"), CALLER).unwrap();
    std::fs::write(other.join("a.py"), CALLER.replace("top", "zzz")).unwrap();
    index_into(&db_of(&other), &mine);
    let client = launched(&db_of(&other), &mine).await;

    let got = trace_top(&client).await;
    let theirs = call(
        &client,
        "cartog_outline",
        json!({"file": other.join("a.py")}),
    )
    .await;

    assert!(!got.contains("def zzz"), "{got}");
    assert!(theirs.unwrap_err().contains("outside the project"));
}

#[tokio::test]
async fn an_absolute_file_is_found_however_the_index_root_relates_to_the_launch_folder() {
    let dir = TempDir::new().unwrap();
    let repo = dir.path().canonicalize().unwrap();
    let pkg = repo.join("pkg");
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("a.py"), CALLER).unwrap();
    let file = json!({"file": pkg.join("a.py")});

    for indexed_root in [&repo, &pkg] {
        let db = db_of(&repo);
        std::fs::remove_dir_all(repo.join(".cartog")).ok();
        index_into(&db, indexed_root);
        let client = launched(&db, &pkg).await;

        let (text, _) = call(&client, "cartog_outline", file.clone()).await.unwrap();

        assert!(text.contains("\"leaf\""), "{indexed_root:?}: {text}");
    }
}

/// The index holds `pkg/a.py` as `a.py`; `repo/a.py` is another file.
#[tokio::test]
async fn an_absolute_file_above_the_launch_folder_does_not_match_a_namesake() {
    let dir = TempDir::new().unwrap();
    let repo = dir.path().canonicalize().unwrap();
    let (pkg, db) = (repo.join("pkg"), db_of(&repo));
    std::fs::create_dir_all(&pkg).unwrap();
    std::fs::write(pkg.join("a.py"), CALLER).unwrap();
    std::fs::write(repo.join("a.py"), CALLER).unwrap();
    index_into(&db, &pkg);
    let client = launched(&db, &pkg).await;

    let got = call(
        &client,
        "cartog_outline",
        json!({"file": repo.join("a.py")}),
    )
    .await;

    assert!(got.unwrap_err().contains("outside the project"));
}

fn mark_seeded(root: &Path) {
    Database::open(db_of(root), rag::EMBEDDING_DIM)
        .unwrap()
        .set_metadata(cartog_db::RESOLVE_PENDING_KEY, "1")
        .unwrap();
}

/// `cartog_index` would index this server's project, not the one that answered.
#[tokio::test]
async fn a_seeded_foreign_index_says_where_to_update_it() {
    let world = World::new();
    mark_seeded(&world.base.join("billing"));
    let client = world.client(true).await;
    let fix = format!("`cartog index .` in {}", world.path("billing"));

    for (tool, args) in [
        (
            "cartog_outline",
            json!({"project": "billing", "file": "svc.py"}),
        ),
        ("cartog_stats", json!({"project": "billing"})),
    ] {
        let (text, _) = call(&client, tool, args).await.unwrap();
        assert!(text.contains(&fix), "{tool}: {text}");
        assert!(!text.contains("Run cartog_index"), "{tool}: {text}");
    }
}

#[tokio::test]
async fn stats_says_when_this_index_is_still_the_main_checkouts_copy() {
    let world = World::new();
    mark_seeded(&world.base.join("own"));

    let (text, _) = call(&world.client(false).await, "cartog_stats", json!({}))
        .await
        .unwrap();

    assert!(text.contains("copied from the main checkout"), "{text}");
}

/// A worktree or clone inside an indexed project is another tree: its files are not in that index.
#[tokio::test]
async fn a_path_inside_a_nested_checkout_does_not_answer_from_the_outer_project() {
    let world = World::new();
    let billing = world.base.join("billing");
    std::fs::create_dir_all(billing.join(".git")).unwrap();
    for (folder, link_is_file) in [("wt", true), ("vendored", false)] {
        std::fs::create_dir_all(billing.join(folder).join("src")).unwrap();
        let link = billing.join(folder).join(".git");
        if link_is_file {
            std::fs::write(link, "gitdir: elsewhere\n").unwrap();
        } else {
            std::fs::create_dir(link).unwrap();
        }
    }
    let client = world.client(true).await;

    for inside in ["billing/wt", "billing/wt/src", "billing/vendored/src"] {
        let err = outline_of(&client, &world.path(inside)).await.unwrap_err();
        assert!(err.contains("has no index"), "{inside}: {err}");
    }
    assert_resolves(&client, &world.path("billing"), "billing").await;
}

#[tokio::test]
async fn stats_of_another_project_still_warns_about_its_oversized_wal() {
    let world = World::new();
    let client = world.client(true).await;
    // A sparse file: only its size is read, and SQLite ignores a WAL without a header.
    let wal = world.base.join("billing/.cartog/db.sqlite-wal");
    std::fs::File::create(&wal)
        .unwrap()
        .set_len(2 << 30)
        .unwrap();

    let (text, structured) = call(&client, "cartog_stats", json!({"project": "billing"}))
        .await
        .unwrap();

    assert!(text.contains("warning:"), "{text}");
    assert!(structured["wal_bytes"].as_u64().is_some(), "{structured}");
    assert!(structured["warning"].is_string(), "{structured}");
}

/// Claude Code shows the model `structuredContent` only.
#[tokio::test]
async fn a_foreign_answer_says_to_keep_passing_the_project() {
    let world = World::new();
    let client = world.client(true).await;

    let (_, structured) = outline_of(&client, "billing").await.unwrap();

    let hint = structured["hint"].as_str().unwrap_or_default();
    assert!(hint.contains("same `project`"), "{structured}");
}

/// Two indexes can share a root, so only `db_path` names the one that matched.
#[tokio::test]
async fn a_match_is_followed_up_in_the_index_it_came_from() {
    let world = World::new();
    let twin = world.base.join("twin/.cartog/db.sqlite");
    index_project(&world.base.join("twin"), "twin");
    let facts = cartog_registry::ProjectFacts::identity_only(twin, world.base.join("billing"));
    cartog_registry::record_project_at(&world.registry, &facts);
    let client = world.client(true).await;

    let args = json!({"query": "twin_charge"});
    let (text, found) = call(&client, "cartog_search_all", args).await.unwrap();
    let db_path = found["projects"][0]["db_path"].as_str().unwrap();
    let args = json!({"name": "twin_charge", "project": db_path});
    let (_, refs) = call(&client, "cartog_refs", args).await.unwrap();

    assert!(text.contains(&format!("project: {db_path}")), "{text}");
    assert!(!refs["results"].as_array().unwrap().is_empty(), "{refs}");
}

/// `project` is refused under names-only access, so the hint must not name it.
#[tokio::test]
async fn a_names_only_server_never_suggests_the_project_argument() {
    let world = World::new();
    let client = connect(world.server(false).with_federated(Federation::Names)).await;

    let args = json!({"query": "billing_charge"});
    let (_, structured) = call(&client, "cartog_search_all", args).await.unwrap();

    let hint = structured["hint"].as_str().unwrap_or_default();
    assert!(hint.contains("cartog refs <symbol> --db"), "{structured}");
    assert!(!hint.contains("`project`"), "{structured}");
}

#[tokio::test]
async fn the_project_list_says_how_to_use_it_in_structured_content() {
    let world = World::new();
    let client = world.client(true).await;

    let (_, structured) = call(&client, "cartog_list_projects", json!({}))
        .await
        .unwrap();

    let hint = structured["hint"].as_str().unwrap_or_default();
    assert!(hint.contains("as `project`"), "{structured}");
    let names = structured["projects"].to_string();
    assert!(names.contains("billing"), "{structured}");
}

#[tokio::test]
async fn a_miss_suggests_another_way_to_search() {
    let world = World::new();
    let client = world.client(true).await;

    let args = json!({"query": "zzqxnomatch"});
    let (_, structured) = call(&client, "cartog_search", args).await.unwrap();

    let hint = structured["hint"].as_str().unwrap_or_default();
    assert!(hint.contains("cartog_rag_search"), "{structured}");
    assert!(!hint.contains("cartog_refs"), "{structured}");
}

#[tokio::test]
async fn a_copied_index_warns_in_structured_content() {
    let world = World::new();
    mark_seeded(&world.base.join("own"));
    mark_seeded(&world.base.join("billing"));
    let client = world.client(true).await;
    let own_fix = "Run cartog_index".to_string();
    let foreign_fix = format!("`cartog index .` in {}", world.path("billing"));

    for (tool, args, fix) in [
        ("cartog_map", json!({}), &own_fix),
        ("cartog_stats", json!({}), &own_fix),
        ("cartog_map", json!({"project": "billing"}), &foreign_fix),
        ("cartog_stats", json!({"project": "billing"}), &foreign_fix),
    ] {
        let (_, structured) = call(&client, tool, args).await.unwrap();
        let warning = structured["warning"].as_str().unwrap_or_default();
        assert!(
            warning.contains("copied from the main checkout"),
            "{tool}: {structured}"
        );
        assert!(warning.contains(fix.as_str()), "{tool}: {structured}");
    }
}

#[tokio::test]
async fn a_cross_project_match_points_at_refs() {
    let world = World::new();
    let client = world.client(true).await;

    let (text, structured) = call(
        &client,
        "cartog_search_all",
        json!({"query": "billing_charge"}),
    )
    .await
    .unwrap();

    let hint = structured["hint"].as_str().unwrap_or_default();
    assert!(hint.contains("cartog_refs"), "{structured}");
    assert!(text.contains(hint), "{text}");
}

#[tokio::test]
async fn search_all_refuses_a_relative_under() {
    let world = World::new();
    let client = world.client(true).await;

    let args = json!({"query": "billing_charge", "under": "."});
    let err = call(&client, "cartog_search_all", args).await.unwrap_err();

    assert!(
        err.contains("`under` must be an absolute directory"),
        "{err}"
    );
}
