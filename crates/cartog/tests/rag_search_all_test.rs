//! `cartog rag search --all` through the binary: flags and the JSON shape.

use std::path::Path;
use std::process::{Command, Output};

use tempfile::TempDir;

fn cartog(home: &Path, cwd: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cartog"))
        .args(args)
        .current_dir(cwd)
        .env("HOME", home)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_STATE_HOME", home.join("state"))
        .env("CARTOG_REGISTRY", home.join("projects.sqlite"))
        .output()
        .expect("cartog runs")
}

#[test]
fn fan_out_flags_require_all() {
    let dir = TempDir::new().unwrap();
    for flag in [
        ["--under", "."],
        ["--lang", "rust"],
        ["--max-projects", "2"],
    ] {
        let out = cartog(
            dir.path(),
            dir.path(),
            &["rag", "search", "q", flag[0], flag[1]],
        );

        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(2), "{flag:?}: {stderr}");
        assert!(stderr.contains("--all"), "{flag:?}: {stderr}");
    }
}

#[test]
fn all_with_json_finds_another_project_even_without_a_provider() {
    let dir = TempDir::new().unwrap();
    let billing = dir.path().join("billing");
    let here = dir.path().join("here");
    std::fs::create_dir_all(&billing).unwrap();
    std::fs::create_dir_all(&here).unwrap();
    std::fs::write(billing.join(".cartog.toml"), "").unwrap();
    std::fs::write(
        billing.join("svc.py"),
        "def canary_rollout():\n    # start the canary deployment\n    return 1\n",
    )
    .unwrap();
    let indexed = cartog(dir.path(), &billing, &["index", ".", "--no-lsp"]);
    assert!(
        indexed.status.success(),
        "{}",
        String::from_utf8_lossy(&indexed.stderr)
    );
    // Port 9 refuses, so no model is loaded or downloaded.
    std::fs::write(
        here.join(".cartog.toml"),
        "[embedding]\nprovider = \"ollama\"\n[embedding.ollama]\nbase_url = \"http://127.0.0.1:9\"\n",
    )
    .unwrap();

    let out = cartog(
        dir.path(),
        &here,
        &["--json", "rag", "search", "canary", "--all"],
    );

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "{stderr}");
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["projects"][0]["name"], "billing", "{value}");
    assert_eq!(
        value["projects"][0]["results"][0]["symbol"]["name"],
        "canary_rollout"
    );
    assert!(value["note"].as_str().unwrap().contains("Keyword-only"));
}
