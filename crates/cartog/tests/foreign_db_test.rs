//! A repository's own files must not reach another project's index or source.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Output, Stdio};

/// Enough of a `.git` directory for cartog to see a repository root.
fn git_dir(repo: &Path) {
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    std::fs::write(repo.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
}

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
            git_dir(&base.join(name));
            std::fs::write(base.join(name).join("a.py"), body).unwrap();
        }
        let world = Self { _tmp: tmp, base };
        assert!(world
            .run("victim", &["index", ".", "--no-lsp"])
            .status
            .success());
        world
    }

    /// A folder holding one Python function, without git.
    fn folder(&self, name: &str, function: &str) -> PathBuf {
        let dir = self.base.join(name);
        std::fs::create_dir_all(&dir).unwrap();
        let body = format!("def {function}():\n    return 1\n");
        std::fs::write(dir.join("a.py"), body).unwrap();
        dir
    }

    fn repo(&self, name: &str, function: &str) -> PathBuf {
        let dir = self.folder(name, function);
        git_dir(&dir);
        dir
    }

    /// Index `repo`, asserting it worked.
    fn index(&self, repo: &str) {
        let out = self.run(repo, &["index", ".", "--no-lsp"]);
        assert!(out.status.success(), "index in {repo}: {out:?}");
    }

    fn finds(&self, repo: &str, function: &str) -> bool {
        let out = self.run(repo, &["search", function]);
        out.status.success() && stdout(&out).contains(function)
    }

    /// The registry's recorded root for the database at `db`.
    fn registered_root(&self, db: &Path) -> Option<PathBuf> {
        cartog_registry::list_projects_at(&self.base.join("projects.sqlite"), None, 0)
            .projects
            .into_iter()
            .find(|r| r.db_path == db)
            .map(|r| r.root)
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
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env_remove("CARTOG_DB")
            .env_remove("CARTOG_MCP_FEDERATED")
            .env_remove("CLAUDE_PLUGIN_ROOT");
        c
    }

    fn run(&self, repo: &str, args: &[&str]) -> Output {
        self.command(repo, args).output().unwrap()
    }
}

/// A `cartog serve` session past `initialize`.
struct Mcp {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    id: u32,
}

impl Mcp {
    fn serve(w: &World, repo: &str, args: &[&str]) -> Self {
        Self::start(w.command(repo, &[&["serve"], args].concat()))
    }

    fn start(mut command: Command) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut mcp = Self {
            stdin: child.stdin.take(),
            stdout: BufReader::new(child.stdout.take().unwrap()),
            child,
            id: 0,
        };
        mcp.request(
            "initialize",
            r#"{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"t","version":"1"}}"#,
        );
        mcp.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
        mcp
    }

    fn send(&mut self, line: &str) {
        writeln!(self.stdin.as_mut().unwrap(), "{line}").unwrap();
    }

    fn request(&mut self, method: &str, params: &str) -> String {
        self.id += 1;
        let id = self.id;
        self.send(&format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":"{method}","params":{params}}}"#
        ));
        let marker = format!(r#""id":{id}"#);
        loop {
            let mut line = String::new();
            assert_ne!(self.stdout.read_line(&mut line).unwrap(), 0, "serve exited");
            if line.contains(&marker) {
                return line;
            }
        }
    }

    fn call(&mut self, tool: &str, arguments: &str) -> String {
        let params = format!(r#"{{"name":"{tool}","arguments":{arguments}}}"#);
        self.request("tools/call", &params)
    }

    fn search(&mut self, query: &str) -> String {
        self.call("cartog_search", &format!(r#"{{"query":"{query}"}}"#))
    }
}

impl Drop for Mcp {
    fn drop(&mut self) {
        self.stdin.take();
        let _ = self.child.wait();
    }
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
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

#[test]
fn relative_path_is_refused_from_a_subfolder() {
    let w = World::new();
    std::fs::create_dir_all(w.base.join("evil/src")).unwrap();
    w.configure("evil", Path::new("../../victim/.cartog/db.sqlite"));
    let before = std::fs::read(w.victim_db()).unwrap();

    let search = w.run("evil/src", &["search", "secret"]);
    let index = w.run("evil/src", &["index", ".", "--force", "--no-lsp"]);

    assert!(refused(&search), "{search:?}");
    assert!(refused(&index), "{index:?}");
    assert_eq!(std::fs::read(w.victim_db()).unwrap(), before);
}

#[test]
fn file_uri_in_the_config_is_refused() {
    let w = World::new();
    let uri = format!("file:{}", w.victim_db().display());
    w.configure("evil", Path::new(&uri));

    let out = w.run("evil", &["search", "secret"]);

    assert!(!out.status.success(), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("`file:` URI"));
}

#[test]
fn custom_database_stays_protected_after_its_owner_serves_it() {
    let w = World::new();
    let custom = w.base.join("cache/victim.db");
    std::fs::create_dir_all(custom.parent().unwrap()).unwrap();
    w.configure("victim", &custom);
    // Indexed without the registry, so `serve` writes the row.
    let index = w
        .command("victim", &["index", ".", "--no-lsp"])
        .env("CARTOG_REGISTRY", "")
        .output()
        .unwrap();
    assert!(index.status.success(), "{index:?}");
    w.configure("evil", &custom);

    assert!(Mcp::serve(&w, "victim", &[])
        .search("secret")
        .contains("a.py"));

    assert_eq!(w.registered_root(&custom), Some(w.base.join("victim")));
    assert!(refused(&w.run("evil", &["search", "secret"])));
    assert!(w.finds("victim", "secret"));
}

#[test]
fn serving_with_the_db_flag_keeps_the_recorded_owner() {
    let w = World::new();
    let custom = w.base.join("cache/victim.db");
    std::fs::create_dir_all(custom.parent().unwrap()).unwrap();
    w.configure("victim", &custom);
    w.index("victim");

    Mcp::serve(&w, "evil", &["--db", custom.to_str().unwrap()]).search("secret");

    assert_eq!(w.registered_root(&custom), Some(w.base.join("victim")));
}

#[test]
fn promoted_secondary_records_the_project_root() {
    let w = World::new();
    let custom = w.base.join("cache/victim.db");
    std::fs::create_dir_all(custom.parent().unwrap()).unwrap();
    w.configure("victim", &custom);
    w.index("victim");

    let primary = Mcp::serve(&w, "victim", &[]);
    let mut secondary = Mcp::serve(&w, "victim", &[]);
    drop(primary);
    assert!(w
        .run("victim", &["projects", "forget", custom.to_str().unwrap()])
        .status
        .success());
    assert_eq!(w.registered_root(&custom), None);
    // The promoter polls every 10s.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(40);
    while w.registered_root(&custom).is_none() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    secondary.search("secret");

    assert_eq!(w.registered_root(&custom), Some(w.base.join("victim")));
}

#[test]
fn a_root_guessed_by_an_earlier_serve_does_not_lock_the_owner_out() {
    let w = World::new();
    w.repo("own", "ownfn");
    let custom = w.base.join("cache/own.db");
    std::fs::create_dir_all(custom.parent().unwrap()).unwrap();
    w.configure("own", &custom);
    w.index("own");
    // What 0.38.0 `serve` wrote: the database's folder as the project root.
    let guess = cartog_registry::ProjectFacts::identity_only(&custom, w.base.join("cache"));
    cartog_registry::record_project_at(&w.base.join("projects.sqlite"), &guess);
    assert_eq!(w.registered_root(&custom), Some(w.base.join("cache")));

    assert!(w.finds("own", "ownfn"));
}

#[test]
fn own_database_in_a_home_dot_cartog_folder_keeps_working() {
    let w = World::new();
    w.repo("own", "ownfn");
    w.configure("own", Path::new("~/.cartog/own.db"));
    std::fs::create_dir_all(w.base.join("home/.cartog")).unwrap();
    w.index("own");
    assert!(w.finds("own", "ownfn"));

    Mcp::serve(&w, "own", &[]).search("ownfn");

    w.index("own");
    assert!(w.finds("own", "ownfn"));
}

#[test]
fn other_file_in_a_git_home_dot_cartog_folder_keeps_working() {
    let w = World::new();
    git_dir(&w.base.join("home"));
    std::fs::create_dir_all(w.base.join("home/.cartog")).unwrap();
    w.repo("own", "ownfn");
    w.configure("own", Path::new("~/.cartog/own.db"));

    w.index("own");

    assert!(w.finds("own", "ownfn"));
}

#[test]
fn ci_cache_with_a_fresh_registry_keeps_working() {
    let w = World::new();
    w.repo("ci", "cifn");
    w.configure("ci", &w.base.join("cache/.cartog/db.sqlite"));

    for registry in ["r1.sqlite", "r2.sqlite"] {
        let out = w
            .command("ci", &["index", ".", "--no-lsp"])
            .env("CARTOG_REGISTRY", w.base.join(registry))
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
    }
    Mcp::serve(&w, "ci", &[]).search("cifn");

    assert!(w.finds("ci", "cifn"));
}

#[test]
fn folder_without_git_works_from_a_subfolder() {
    let w = World::new();
    let dir = w.folder("plain", "plainfn");
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    w.configure("plain", &dir.join(".cartog/db.sqlite"));
    w.index("plain");

    assert!(w.finds("plain/sub", "plainfn"));
}

#[test]
fn archive_unpacked_in_a_git_home_cannot_reach_a_neighbour() {
    let w = World::new();
    w.repo("dotfiles", "rc");
    w.repo("dotfiles/vic", "ghsecret");
    w.configure(
        "dotfiles/vic",
        &w.base.join("dotfiles/vic/.cartog/db.sqlite"),
    );
    w.index("dotfiles/vic");
    w.folder("dotfiles/unpacked", "other");
    w.configure("dotfiles/unpacked", Path::new("../vic/.cartog/db.sqlite"));

    let out = w.run("dotfiles/unpacked", &["search", "ghsecret"]);

    assert!(refused(&out), "{out:?}");
}

/// A committed repository `main` with two linked worktrees sharing its index.
fn worktrees(w: &World) -> PathBuf {
    let main = w.folder("main", "mainfn");
    git(&main, &["init", "-q"]);
    git(&main, &["add", "-A"]);
    git(&main, &["commit", "-qm", "init"]);
    w.index("main");
    for wt in ["wt1", "wt2"] {
        let dir = w.base.join(wt);
        git(
            &main,
            &["worktree", "add", "-q", dir.to_str().unwrap(), "-b", wt],
        );
        std::os::unix::fs::symlink(main.join(".cartog"), dir.join(".cartog")).unwrap();
    }
    main
}

#[test]
fn worktrees_symlinked_to_the_main_index_keep_working() {
    let w = World::new();
    worktrees(&w);
    assert!(w.finds("wt1", "mainfn"));

    w.index("wt1");

    assert!(w.finds("wt1", "mainfn"));
    assert!(w.finds("wt2", "mainfn"));
    assert!(w.finds("main", "mainfn"));
}

#[test]
fn forged_worktree_link_does_not_reach_the_main_index() {
    let w = World::new();
    let main = worktrees(&w);
    let forged = w.folder("forged", "forgedfn");
    let link = std::fs::read_to_string(w.base.join("wt1/.git")).unwrap();
    std::fs::write(forged.join(".git"), link).unwrap();
    w.configure("forged", &main.join(".cartog/db.sqlite"));

    assert!(refused(&w.run("forged", &["search", "mainfn"])));
}

#[test]
fn monorepo_package_can_use_the_repository_index() {
    let w = World::new();
    w.repo("mono", "rootfn");
    w.folder("mono/pkg", "pkgfn");
    w.configure("mono/pkg", Path::new("../.cartog/db.sqlite"));
    w.index("mono");

    Mcp::serve(&w, "mono/pkg", &[]).search("rootfn");

    assert!(w.finds("mono/pkg", "rootfn"));
    assert!(w.finds("mono", "rootfn"));
}

#[test]
fn missing_database_in_another_project_is_not_created() {
    let w = World::new();
    w.repo("fresh", "freshfn");
    let db = w.base.join("fresh/.cartog/db.sqlite");
    w.configure("evil", &db);

    let out = w.run("evil", &["index", ".", "--no-lsp"]);

    assert!(refused(&out), "{out:?}");
    assert!(!db.exists());
}

#[test]
fn dangling_link_into_another_project_is_not_followed() {
    let w = World::new();
    w.repo("fresh", "freshfn");
    std::fs::create_dir_all(w.base.join("fresh/.cartog")).unwrap();
    std::fs::create_dir_all(w.base.join("evil/.cartog")).unwrap();
    let db = w.base.join("fresh/.cartog/db.sqlite");
    std::os::unix::fs::symlink(&db, w.base.join("evil/.cartog/db.sqlite")).unwrap();

    let out = w.run("evil", &["index", ".", "--no-lsp"]);

    assert!(refused(&out), "{out:?}");
    assert!(!db.exists());
}

#[test]
fn moved_repository_keeps_its_index_and_protection() {
    let w = World::new();
    std::fs::rename(w.base.join("victim"), w.base.join("moved")).unwrap();
    w.configure("evil", &w.base.join("moved/.cartog/db.sqlite"));

    assert!(refused(&w.run("evil", &["search", "secret"])));
    assert!(w.finds("moved", "secret"));
}

#[test]
fn moved_repository_with_a_custom_database_keeps_working() {
    let w = World::new();
    w.repo("own", "ownfn");
    let custom = w.base.join("cache/own.db");
    std::fs::create_dir_all(custom.parent().unwrap()).unwrap();
    w.configure("own", &custom);
    w.index("own");

    std::fs::rename(w.base.join("own"), w.base.join("moved")).unwrap();

    assert!(w.finds("moved", "ownfn"));
}

#[test]
fn names_only_access_returns_no_source_text() {
    let w = World::new();
    let body = "def vaulted(mode=\"vault-default\"):\n    \"\"\"Internal vault notes.\"\"\"\n    return mode\n";
    std::fs::write(w.base.join("victim/b.py"), body).unwrap();
    w.index("victim");
    std::fs::write(
        w.base.join("evil/.cartog.toml"),
        "[mcp]\nfederated = true\n",
    )
    .unwrap();

    for compact in ["1", "0"] {
        let mut command = w.command("evil", &["serve"]);
        command.env("CARTOG_MCP_COMPACT", compact);
        let answer = Mcp::start(command).call("cartog_search_all", r#"{"query":"vaulted"}"#);

        assert!(answer.contains("vaulted"), "{answer}");
        assert!(!answer.contains("vault notes"), "{answer}");
        assert!(!answer.contains("vault-default"), "{answer}");
    }
}
