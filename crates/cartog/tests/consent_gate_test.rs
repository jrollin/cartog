//! Integration tests for the consent gate: a config-less, un-indexed repo must
//! never get a `.cartog/` from cartog running on its own.
//!
//! - Write commands (`index` / `rag index` / `watch`) refuse without consent.
//! - Read commands return the empty-index hint and create nothing.
//! - Consent is granted by `cartog init`, an existing index, or
//!   `CARTOG_AUTO_INIT` (the env bypass writes no config file).
//!
//! The harness mirrors `init_test.rs`: the built binary in a temp git repo with
//! an isolated HOME so it can't read the developer's real config or state.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn cartog_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_cartog"))
}

struct Sandbox {
    repo: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Sandbox {
    fn new() -> Self {
        let repo = tempfile::TempDir::new().unwrap();
        let home = tempfile::TempDir::new().unwrap();
        fs::create_dir_all(repo.path().join(".git")).unwrap();
        // A trivial source file so a permitted index has something to do.
        fs::write(repo.path().join("a.rs"), "fn main() {}\n").unwrap();
        Self { repo, home }
    }

    fn cmd(&self, args: &[&str]) -> std::process::Output {
        self.cmd_env(args, &[])
    }

    fn cmd_env(&self, args: &[&str], env: &[(&str, &str)]) -> std::process::Output {
        let mut c = Command::new(cartog_bin());
        c.args(args)
            .current_dir(self.repo.path())
            .env("HOME", self.home.path())
            .env("XDG_CONFIG_HOME", self.home.path().join(".config"))
            .env("XDG_DATA_HOME", self.home.path().join(".local/share"))
            .env("XDG_STATE_HOME", self.home.path().join(".local/state"))
            .env_remove("CARGO_HOME")
            // The gate keys on this env var; clear any ambient value so tests
            // are deterministic regardless of the developer's shell.
            .env_remove("CARTOG_AUTO_INIT");
        for (k, v) in env {
            c.env(k, v);
        }
        c.output().expect("failed to spawn cartog")
    }

    fn has(&self, rel: &str) -> bool {
        self.repo.path().join(rel).exists()
    }
}

fn stderr(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

fn stdout(out: &std::process::Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn index_refuses_fresh_repo_without_config() {
    let sb = Sandbox::new();
    let out = sb.cmd(&["index", "."]);
    assert!(
        !out.status.success(),
        "index must refuse a fresh repo: stdout={} stderr={}",
        stdout(&out),
        stderr(&out)
    );
    let err = stderr(&out);
    assert!(
        err.contains(".cartog.toml") || err.contains("cartog init"),
        "refusal must name the fix: {err}"
    );
    assert!(
        !sb.has(".cartog"),
        ".cartog/ must NOT be created by a refused index"
    );
}

#[test]
fn rag_index_refuses_fresh_repo_without_config() {
    let sb = Sandbox::new();
    let out = sb.cmd(&["rag", "index", "."]);
    assert!(!out.status.success(), "rag index must refuse a fresh repo");
    assert!(
        !sb.has(".cartog"),
        ".cartog/ must NOT be created by a refused rag index"
    );
}

#[test]
fn read_command_no_create_on_fresh_repo() {
    let sb = Sandbox::new();
    let out = sb.cmd(&["search", "foo"]);
    // Read commands succeed (exit 0) and just report empty.
    assert!(
        out.status.success(),
        "search on a fresh repo should exit 0: stderr={}",
        stderr(&out)
    );
    // The empty-index hint guides the user from the empty result to opting in.
    let so = stdout(&out);
    assert!(
        so.contains("index is empty") && so.contains("cartog init"),
        "search must surface the empty-index hint pointing at cartog init: {so}"
    );
    assert!(
        !sb.has(".cartog"),
        ".cartog/ must NOT be created by a read command on a fresh repo"
    );
}

#[test]
fn index_allows_with_auto_init() {
    let sb = Sandbox::new();
    let out = sb.cmd_env(&["index", "."], &[("CARTOG_AUTO_INIT", "1")]);
    assert!(
        out.status.success(),
        "CARTOG_AUTO_INIT must permit indexing: stderr={}",
        stderr(&out)
    );
    assert!(
        sb.has(".cartog/db.sqlite"),
        "AUTO_INIT index must create the DB"
    );
    assert!(
        !sb.has(".cartog.toml"),
        "AUTO_INIT must NOT write a config file — only `cartog init` does"
    );
}

#[test]
fn index_allows_after_init() {
    let sb = Sandbox::new();
    // init writes config only…
    let init = sb.cmd(&["init"]);
    assert!(init.status.success(), "init failed: {}", stderr(&init));
    assert!(sb.has(".cartog.toml"));
    assert!(
        !sb.has(".cartog/db.sqlite"),
        "init must not create the DB (that's `index`'s job)"
    );
    // …then index is permitted by the now-present config.
    let out = sb.cmd(&["index", "."]);
    assert!(
        out.status.success(),
        "index after init must succeed: stderr={}",
        stderr(&out)
    );
    assert!(
        sb.has(".cartog/db.sqlite"),
        "index after init must build the DB"
    );
}

#[test]
fn serve_starts_degraded_without_creating_dir() {
    use std::process::Stdio;
    // `cartog serve` (no --watch) on a config-less, un-indexed repo must come
    // up degraded and create no `.cartog/`. Closed stdin → the rmcp stdio loop
    // sees EOF and the process exits; the exact exit code on immediate EOF is
    // transport-level (identical for a normally-opened serve), so we don't
    // assert it. The consent-gate guarantee is: nothing was materialized.
    let sb = Sandbox::new();
    let mut child = Command::new(cartog_bin())
        .args(["serve"])
        .current_dir(sb.repo.path())
        .env("HOME", sb.home.path())
        .env("XDG_CONFIG_HOME", sb.home.path().join(".config"))
        .env("XDG_DATA_HOME", sb.home.path().join(".local/share"))
        .env("XDG_STATE_HOME", sb.home.path().join(".local/state"))
        .env_remove("CARGO_HOME")
        .env_remove("CARTOG_AUTO_INIT")
        .stdin(Stdio::null()) // immediate EOF → server exits
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to spawn cartog serve");
    child.wait().expect("serve did not exit");
    assert!(
        !sb.has(".cartog"),
        "degraded serve must NOT create .cartog/ for a config-less repo"
    );
}

#[test]
fn serve_with_config_creates_index_dir() {
    use std::process::Stdio;
    // Contrast: with a `.cartog.toml` present, serve IS consented and opens the
    // DB for real — creating `.cartog/db.sqlite`. This pins that the previous
    // test's "no .cartog/" is the consent gate at work, not serve never
    // creating anything.
    let sb = Sandbox::new();
    fs::write(sb.repo.path().join(".cartog.toml"), "[database]\n").unwrap();
    let mut child = Command::new(cartog_bin())
        .args(["serve"])
        .current_dir(sb.repo.path())
        .env("HOME", sb.home.path())
        .env("XDG_CONFIG_HOME", sb.home.path().join(".config"))
        .env("XDG_DATA_HOME", sb.home.path().join(".local/share"))
        .env("XDG_STATE_HOME", sb.home.path().join(".local/state"))
        .env_remove("CARGO_HOME")
        .env_remove("CARTOG_AUTO_INIT")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to spawn cartog serve");
    child.wait().expect("serve did not exit");
    assert!(
        sb.has(".cartog/db.sqlite"),
        "serve with a config present must open (create) the DB"
    );
}

#[test]
fn index_allows_when_db_already_exists_without_config() {
    // Branch 1: once an index exists the project is de-facto opted in, even
    // with no config and no env var — steady-state updates keep working.
    let sb = Sandbox::new();
    // Bootstrap a DB via AUTO_INIT (writes no config), then drop the env var.
    let boot = sb.cmd_env(&["index", "."], &[("CARTOG_AUTO_INIT", "1")]);
    assert!(boot.status.success());
    assert!(sb.has(".cartog/db.sqlite"));
    assert!(!sb.has(".cartog.toml"));

    // Re-index with no config and no env — the existing DB grants consent.
    let out = sb.cmd(&["index", "."]);
    assert!(
        out.status.success(),
        "re-indexing an existing DB without config must work: stderr={}",
        stderr(&out)
    );
}

/// A `.cartog.toml` that exists but cannot be parsed is still an opt-in — the
/// consent gate must not report it as "no .cartog.toml in this project", which
/// is what deriving consent from parse success used to do.
///
/// It is nonetheless refused, for a different and honest reason: the unreadable
/// config may have set `[database] path`, so creating a fresh index at the
/// default location could materialize `.cartog/` somewhere the user configured
/// away from. The error must name the real cause, and nothing may be created.
#[test]
fn unparseable_config_is_consent_but_refuses_to_guess_the_db_path() {
    let sb = Sandbox::new();
    // Unclosed table header: a hard syntax error, not a recoverable stray key.
    fs::write(
        sb.repo.path().join(".cartog.toml"),
        "[database\npath = \"custom/db.sqlite\"\n",
    )
    .unwrap();

    let out = sb.cmd(&["index", "."]);
    let err = stderr(&out);
    assert!(
        !out.status.success(),
        "must not guess a db path from an unreadable config: stdout={} stderr={err}",
        stdout(&out)
    );
    assert!(
        !err.contains("no .cartog.toml in this project"),
        "must not claim the config is missing when it exists: {err}"
    );
    assert!(
        err.contains("[database] path` could not be read"),
        "refusal must name the real reason: {err}"
    );
    assert!(
        !sb.has(".cartog"),
        "nothing may be created at the default location"
    );
}

/// Same unreadable config, but `--db` settles the location explicitly — consent
/// is granted and indexing proceeds.
#[test]
fn unparseable_config_with_explicit_db_flag_indexes() {
    let sb = Sandbox::new();
    fs::write(
        sb.repo.path().join(".cartog.toml"),
        "[database\npath = \"x\"\n",
    )
    .unwrap();

    let out = sb.cmd(&["index", ".", "--db", "chosen/db.sqlite"]);
    assert!(
        out.status.success(),
        "an explicit --db must override an unreadable config: stdout={} stderr={}",
        stdout(&out),
        stderr(&out)
    );
    assert!(
        sb.has("chosen/db.sqlite"),
        "index must land where --db said"
    );
}

/// `serve` must honor the same db-path uncertainty the CLI does.
///
/// The MCP server creates its own database from the `allow_create` flag, so an
/// early version of the guard — which only bailed in the CLI dispatch path —
/// left `serve` materializing `.cartog/` at the default location while
/// `cartog index` refused on the identical repo. Found by driving the real
/// Claude agent CLI against the local binary.
#[test]
fn serve_with_unparseable_config_stays_degraded_and_creates_nothing() {
    use std::process::Stdio;
    let sb = Sandbox::new();
    fs::write(
        sb.repo.path().join(".cartog.toml"),
        "[database\npath = \"custom/db.sqlite\"\n",
    )
    .unwrap();

    let mut child = Command::new(cartog_bin())
        .args(["serve"])
        .current_dir(sb.repo.path())
        .env("HOME", sb.home.path())
        .env("XDG_CONFIG_HOME", sb.home.path().join(".config"))
        .env("XDG_DATA_HOME", sb.home.path().join(".local/share"))
        .env("XDG_STATE_HOME", sb.home.path().join(".local/state"))
        .env_remove("CARGO_HOME")
        .env_remove("CARTOG_AUTO_INIT")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("failed to spawn cartog serve");
    child.wait().expect("serve did not exit");

    assert!(
        !sb.has(".cartog"),
        "serve must not guess the default db path when the config that names it \
         could not be read"
    );
    assert!(
        !sb.has("custom/db.sqlite"),
        "and must not invent the unreadable config's path either"
    );
}

/// A folder holding indexed projects must never be told to index itself.
#[test]
fn a_folder_of_indexed_projects_is_pointed_at_them_instead_of_init() {
    let sb = Sandbox::new();
    fs::remove_dir_all(sb.repo.path().join(".git")).unwrap();
    let project = sb.repo.path().join("billing");
    fs::create_dir_all(project.join(".git")).unwrap();
    fs::write(project.join(".git/HEAD"), "ref: x\n").unwrap();
    fs::write(project.join("a.rs"), "fn billing() {}\n").unwrap();
    let indexed = Command::new(cartog_bin())
        .args(["index", "."])
        .current_dir(&project)
        .env("HOME", sb.home.path())
        .env("XDG_CONFIG_HOME", sb.home.path().join(".config"))
        .env("XDG_DATA_HOME", sb.home.path().join(".local/share"))
        .env("XDG_STATE_HOME", sb.home.path().join(".local/state"))
        .env("CARTOG_AUTO_INIT", "1")
        .env_remove("CARTOG_REGISTRY")
        .output()
        .expect("failed to spawn cartog");
    assert!(indexed.status.success(), "{}", stderr(&indexed));

    for args in [
        &["search", "billing"][..],
        &["refs", "billing"],
        &["map"],
        &["stats"],
        &["doctor"],
        &["index", "."],
    ] {
        let out = sb.cmd_env(args, &[("CARTOG_REGISTRY", "")]);
        let disabled = format!("{}{}", stdout(&out), stderr(&out));
        assert!(
            !disabled.contains("indexed project(s)"),
            "{args:?}: a disabled registry means none: {disabled}"
        );

        let out = sb.cmd(args);
        let text = format!("{}{}", stdout(&out), stderr(&out));
        assert!(
            text.contains("holds 1 indexed project(s): billing"),
            "{args:?}: {text}"
        );
        assert!(!text.contains("cartog init"), "{args:?}: {text}");
    }
    assert!(!sb.has(".cartog"), "nothing may be created in the folder");
}
