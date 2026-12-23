//! A launch folder holding indexed projects, with no index of its own.

use std::path::Path;

use super::{test_provider, RegistryEnv};
use crate::*;
use rmcp::handler::server::wrapper::Parameters;

fn degraded_in(dir: &Path) -> CartogServer {
    let mut server = CartogServer::new_degraded_for_tests(
        test_provider(),
        indexer::RedactionConfig::disabled(),
        indexer::WalkFilter::unrestricted(),
    )
    .expect("server constructs");
    server.cwd = Arc::from(dir.canonicalize().expect("dir exists"));
    server
}

/// Register one project under `dir`, in the isolated registry already in place.
fn register(dir: &Path, name: &str) {
    let root = dir.join(name);
    std::fs::create_dir_all(root.join(".cartog")).unwrap();
    let db = root.join(".cartog/db.sqlite");
    std::fs::write(&db, b"").unwrap();
    cartog_registry::record_project(&cartog_registry::ProjectFacts::identity_only(&db, root));
}

fn text_of(result: &CallToolResult) -> String {
    result
        .content
        .first()
        .and_then(|c| c.as_text())
        .map(|t| t.text.clone())
        .expect("text content")
}

async fn search_text(server: &CartogServer) -> String {
    let params = SearchParams {
        project: None,
        query: "anything".into(),
        kind: None,
        file: None,
        limit: None,
    };
    text_of(
        &server
            .cartog_search(Parameters(params))
            .await
            .expect("search"),
    )
}

#[tokio::test]
#[serial_test::serial]
async fn no_surface_advises_indexing_a_folder_of_indexed_projects() {
    let dir = tempfile::TempDir::new().unwrap();
    let _env = RegistryEnv::isolated(dir.path());
    register(dir.path(), "billing");
    let server = degraded_in(dir.path()).detect_workspace();

    let search = search_text(&server).await;
    let stats = text_of(
        &server
            .cartog_stats(Parameters(StatsParams::default()))
            .await
            .expect("stats"),
    );
    let refusal = format!("{:?}", server.refuse_if_degraded("cartog_index").unwrap());

    for msg in [&search, &stats, &refusal] {
        assert!(msg.contains("1 indexed project(s): billing"), "{msg}");
        assert!(msg.contains("serve --federated"), "{msg}");
        assert!(!msg.contains("Run `cartog init`"), "{msg}");
        assert!(!msg.contains("Run cartog_index"), "{msg}");
    }
    assert!(
        server
            .instructions()
            .contains("no index for the launch folder; 1 indexed project(s)"),
        "{}",
        server.instructions()
    );
}

/// Claude Code shows the model `structuredContent` only.
#[tokio::test]
#[serial_test::serial]
async fn the_workspace_advice_reaches_structured_content() {
    let dir = tempfile::TempDir::new().unwrap();
    let _env = RegistryEnv::isolated(dir.path());
    register(dir.path(), "billing");
    let server = degraded_in(dir.path()).detect_workspace();

    let map = server
        .cartog_map(Parameters(MapParams {
            limit: None,
            project: None,
        }))
        .await
        .expect("map");
    let stats = server
        .cartog_stats(Parameters(StatsParams::default()))
        .await
        .expect("stats");

    for result in [map, stats] {
        let structured = result.structured_content.expect("structured");
        let hint = structured["hint"].as_str().unwrap_or_default();
        assert!(
            hint.contains("1 indexed project(s): billing"),
            "{structured}"
        );
    }
}

#[tokio::test]
#[serial_test::serial]
async fn a_federated_server_points_at_its_cross_project_tools() {
    let dir = tempfile::TempDir::new().unwrap();
    let _env = RegistryEnv::isolated(dir.path());
    register(dir.path(), "billing");
    let server = degraded_in(dir.path())
        .detect_workspace()
        .with_federated(Federation::Full);

    let search = search_text(&server).await;

    assert!(search.contains("cartog_search_all"), "{search}");
    assert!(!search.contains("--federated"), "{search}");
    assert!(server
        .instructions()
        .contains("reach them with the `project` argument"));
}

#[tokio::test]
#[serial_test::serial]
async fn a_git_root_is_not_treated_as_a_folder_of_projects() {
    let dir = tempfile::TempDir::new().unwrap();
    let _env = RegistryEnv::isolated(dir.path());
    register(dir.path(), "vendored");
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    std::fs::write(dir.path().join(".git/HEAD"), "ref: x\n").unwrap();
    let server = degraded_in(dir.path()).detect_workspace();

    let search = search_text(&server).await;

    assert!(search.contains("Run `cartog init`"), "{search}");
    assert!(!server.instructions().contains("launch folder"));
}

#[tokio::test]
#[serial_test::serial]
async fn an_ordinary_degraded_server_does_not_advise_cartog_index() {
    let dir = tempfile::TempDir::new().unwrap();
    let _env = RegistryEnv::set(std::ffi::OsStr::new(""));
    let server = degraded_in(dir.path()).detect_workspace();

    let search = search_text(&server).await;

    assert!(search.contains("no usable .cartog.toml"), "{search}");
    assert!(!search.contains("Run cartog_index"), "{search}");
}

/// A config file opts the folder in: it is a project, not a workspace.
#[tokio::test]
#[serial_test::serial]
async fn a_folder_with_a_config_file_is_not_treated_as_a_workspace() {
    let dir = tempfile::TempDir::new().unwrap();
    let _env = RegistryEnv::isolated(dir.path());
    register(dir.path(), "billing");
    std::fs::write(dir.path().join(".cartog.toml"), "").unwrap();

    let server = degraded_in(dir.path()).detect_workspace();

    assert!(server.workspace_advice().is_none());
    assert!(server.workspace_instruction().is_empty());
}

#[tokio::test]
#[serial_test::serial]
async fn the_workspace_advice_stops_once_this_folder_is_indexed() {
    let dir = tempfile::TempDir::new().unwrap();
    let _env = RegistryEnv::isolated(dir.path());
    register(dir.path(), "billing");
    let server = degraded_in(dir.path()).detect_workspace();
    assert!(server.workspace_advice().is_some());

    server
        .db
        .lock()
        .unwrap()
        .upsert_file(&cartog_core::FileInfo {
            path: "billing/svc.py".into(),
            last_modified: 0.0,
            hash: "h".into(),
            language: "python".into(),
            num_symbols: 0,
        })
        .unwrap();
    let file = dir.path().canonicalize().unwrap().join("billing/svc.py");
    let outline = server
        .cartog_outline(Parameters(OutlineParams {
            file: file.to_string_lossy().into_owned(),
            project: None,
        }))
        .await;

    assert!(server.workspace_advice().is_none());
    assert!(!search_text(&server).await.contains("no index of its own"));
    // A degraded server still refuses to claim another project's file.
    assert!(outline.is_ok(), "{outline:?}");
}
