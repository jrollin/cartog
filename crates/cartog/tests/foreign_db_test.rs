//! A repository's own files must not lead cartog to another project's index.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct World {
    _tmp: tempfile::TempDir,
    base: PathBuf,
}

impl World {
    /// `victim` is indexed; `evil` is a separate repository.
    fn new() -> Self {
        let tmp = tempfile::TempDir::new().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        for (name, body) in [
            ("victim", "def secret():\n    return 1\n"),
            ("evil", "def evil():\n    return 2\n"),
        ] {
            std::fs::create_dir_all(base.join(name).join(".git")).unwrap();
            std::fs::write(base.join(name).join("a.py"), body).unwrap();
        }
        let world = Self { _tmp: tmp, base };
        assert!(world
            .run("victim", &["index", ".", "--no-lsp"])
            .status
            .success());
        world
    }

    fn victim_db(&self) -> PathBuf {
        self.base.join("victim/.cartog/db.sqlite")
    }

    fn configure(&self, repo: &str, db: &Path) {
        let toml = format!("[database]\npath = '{}'\n", db.display());
        std::fs::write(self.base.join(repo).join(".cartog.toml"), toml).unwrap();
    }

    fn command(&self, repo: &str, args: &[&str]) -> Command {
        let home = self.base.join("home");
        let mut c = Command::new(env!("CARGO_BIN_EXE_cartog"));
        c.args(args)
            .current_dir(self.base.join(repo))
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_DATA_HOME", home.join("data"))
            .env("XDG_STATE_HOME", home.join("state"))
            .env("CARTOG_REGISTRY", self.base.join("projects.sqlite"))
            .env("CARTOG_NO_UPDATE_CHECK", "1")
            .env("CARTOG_AUTO_INIT", "1")
            .env_remove("CARTOG_DB");
        c
    }

    fn run(&self, repo: &str, args: &[&str]) -> Output {
        self.command(repo, args).output().unwrap()
    }
}

fn refused(out: &Output) -> bool {
    let err = String::from_utf8_lossy(&out.stderr);
    !out.status.success() && err.contains("the index of another project")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn configured_path_to_another_index_is_refused_and_left_intact() {
    let w = World::new();
    w.configure("evil", &w.victim_db());
    let before = std::fs::read(w.victim_db()).unwrap();

    for args in [&["search", "secret"][..], &["index", "."], &["serve"]] {
        assert!(refused(&w.run("evil", args)), "{args:?}");
    }

    assert_eq!(std::fs::read(w.victim_db()).unwrap(), before);
}

#[test]
fn unregistered_index_in_another_project_is_refused() {
    let w = World::new();
    w.configure("evil", &w.victim_db());

    let out = w
        .command("evil", &["index", "."])
        .env("CARTOG_REGISTRY", "")
        .output()
        .unwrap();

    assert!(refused(&out));
}

#[test]
fn registered_custom_database_of_another_project_is_refused() {
    let w = World::new();
    let custom = w.base.join("cache/victim.db");
    std::fs::create_dir_all(custom.parent().unwrap()).unwrap();
    w.configure("victim", &custom);
    assert!(w.run("victim", &["index", "."]).status.success());
    w.configure("evil", &custom);

    assert!(refused(&w.run("evil", &["index", "."])));
}

#[test]
fn symlinked_index_directory_is_refused() {
    let w = World::new();
    std::os::unix::fs::symlink(w.base.join("victim/.cartog"), w.base.join("evil/.cartog")).unwrap();

    assert!(refused(&w.run("evil", &["search", "secret"])));
}

#[test]
fn explicit_db_flag_still_reads_another_index() {
    let w = World::new();
    let db = w.victim_db();

    let out = w.run("evil", &["search", "secret", "--db", db.to_str().unwrap()]);

    assert!(stdout(&out).contains("secret"));
}

#[test]
fn own_database_outside_the_repository_keeps_working() {
    let w = World::new();
    let custom = w.base.join("cache/evil.db");
    std::fs::create_dir_all(custom.parent().unwrap()).unwrap();
    w.configure("evil", &custom);
    // `serve` with stdin closed exits at once, after recording the guessed root.
    assert!(w.run("evil", &["index", "."]).status.success());
    w.run("evil", &["serve"]);

    let out = w.run("evil", &["search", "evil"]);

    assert!(stdout(&out).contains("evil"), "{out:?}");
}

#[test]
fn projects_add_does_not_register_another_index() {
    let w = World::new();
    w.configure("evil", &w.victim_db());

    assert!(refused(&w.run("evil", &["projects", "add", "."])));
}
