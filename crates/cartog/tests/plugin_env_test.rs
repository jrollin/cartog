//! The Claude Code plugin's `CARTOG_MCP_FEDERATED` reaches the resolved config.

use std::process::Command;

fn config_json(federated: &str) -> serde_json::Value {
    let repo = tempfile::TempDir::new().unwrap();
    let home = tempfile::TempDir::new().unwrap();
    std::fs::create_dir_all(repo.path().join(".git")).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_cartog"))
        .args(["config", "--json"])
        .current_dir(repo.path())
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join(".config"))
        .env("XDG_STATE_HOME", home.path().join(".local/state"))
        .env("CARTOG_REGISTRY", "")
        .env("CARTOG_MCP_FEDERATED", federated)
        .output()
        .expect("failed to spawn cartog");
    serde_json::from_slice(&out.stdout).expect("config JSON")
}

#[test]
fn a_true_env_value_is_reported_as_the_source() {
    assert_eq!(config_json("true")["mcp"]["env_enabled"], true);
}

#[test]
fn an_unsubstituted_plugin_option_is_ignored() {
    assert!(config_json("${user_config.federated}")["mcp"]
        .get("env_enabled")
        .is_none());
}
