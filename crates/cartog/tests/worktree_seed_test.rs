//! A linked worktree's first index is seeded from the main checkout and must end
//! up equal to a from-scratch index of the worktree.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rusqlite::{Connection, OpenFlags};

struct Sandbox {
    _tmp: tempfile::TempDir,
    home: PathBuf,
    main: PathBuf,
    wt: PathBuf,
}

fn write(dir: &Path, name: &str, body: &str) {
    std::fs::write(dir.join(name), body).unwrap();
}

impl Sandbox {
    /// A main checkout with one commit and a linked worktree on its own branch.
    fn new() -> Self {
        let tmp = tempfile::TempDir::new().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let (home, main, wt) = (base.join("home"), base.join("main"), base.join("wt"));
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&main).unwrap();
        let sb = Self {
            _tmp: tmp,
            home,
            main,
            wt,
        };
        sb.git(&sb.main, &["init", "-q", "-b", "main"]);
        write(&sb.main, ".gitignore", ".cartog/\n");
        write(
            &sb.main,
            "lib.py",
            "def helper():\n    return 1\n\ndef shared():\n    return 2\n",
        );
        write(
            &sb.main,
            "use.py",
            "def run():\n    helper()\n    shared()\n    later()\n    moved()\n",
        );
        write(&sb.main, "moved.py", "def moved():\n    return 3\n");
        write(&sb.main, "change.py", "def before():\n    helper()\n");
        write(&sb.main, "delete.py", "def doomed():\n    return 4\n");
        write(&sb.main, "dirty.py", "def clean():\n    return 5\n");
        sb.commit(&sb.main, "base");
        sb.git(
            &sb.main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "topic",
                sb.wt.to_str().unwrap(),
            ],
        );
        sb
    }

    /// Main moves ahead and keeps uncommitted edits; the worktree diverges.
    fn diverge(&self) {
        write(&self.main, "ahead.py", "def only_main():\n    return 6\n");
        self.commit(&self.main, "main ahead");
        write(&self.main, "dirty.py", "def uncommitted():\n    return 7\n");
        write(&self.main, "untracked.py", "def stray():\n    helper()\n");

        write(
            &self.wt,
            "added.py",
            "def later():\n    helper()\n\ndef shared():\n    return 8\n",
        );
        write(&self.wt, "change.py", "def after():\n    shared()\n");
        std::fs::remove_file(self.wt.join("delete.py")).unwrap();
        write(&self.wt, "moved.py", "\n\n\ndef moved():\n    return 3\n");
        self.commit(&self.wt, "topic");
    }

    fn command(&self, program: &str, cwd: &Path) -> Command {
        let mut c = Command::new(program);
        c.current_dir(cwd)
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", self.home.join(".config"))
            .env("XDG_DATA_HOME", self.home.join(".local/share"))
            .env("XDG_STATE_HOME", self.home.join(".local/state"))
            .env("CARTOG_REGISTRY", "")
            .env("CARTOG_NO_UPDATE_CHECK", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .env_remove("CARTOG_DB")
            .env_remove("CARTOG_AUTO_INIT");
        c
    }

    fn git(&self, cwd: &Path, args: &[&str]) {
        let status = self
            .command("git", cwd)
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    fn commit(&self, cwd: &Path, message: &str) {
        self.git(cwd, &["add", "-A"]);
        self.git(cwd, &["commit", "-qm", message]);
    }

    fn cartog(&self, cwd: &Path, args: &[&str]) -> Output {
        let out = self
            .command(env!("CARGO_BIN_EXE_cartog"), cwd)
            .env("CARTOG_AUTO_INIT", "1")
            .args(args)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "cartog {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        out
    }

    fn index(&self, cwd: &Path, extra: &[&str]) -> Output {
        let mut args = vec!["index", ".", "--no-lsp"];
        args.extend_from_slice(extra);
        self.cartog(cwd, &args)
    }
}

/// Every graph row that a query can observe, in a stable order.
fn graph(root: &Path) -> Vec<String> {
    let db = Connection::open_with_flags(
        root.join(".cartog/db.sqlite"),
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .unwrap();
    let queries = [
        "SELECT quote(id), quote(start_line), quote(end_line), quote(start_byte), quote(end_byte),
                quote(parent_id), quote(signature), quote(in_degree), quote(content_hash),
                quote(subtree_hash) FROM symbols",
        "SELECT quote(source_id), quote(target_name), quote(target_id), quote(kind),
                quote(file_path), quote(line), quote(resolution_state), quote(resolution_source)
         FROM edges",
        "SELECT quote(path), quote(hash), quote(language), quote(num_symbols) FROM files",
        "SELECT quote(symbol_id), quote(content), quote(header) FROM symbol_content",
    ];
    let mut out = Vec::new();
    for sql in queries {
        let mut stmt = db.prepare(sql).unwrap();
        let columns = stmt.column_count();
        let mut rows: Vec<String> = stmt
            .query_map([], |row| {
                (0..columns)
                    .map(|i| row.get::<_, String>(i))
                    .collect::<Result<Vec<_>, _>>()
                    .map(|cells| cells.join(" | "))
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        rows.sort();
        out.extend(rows);
    }
    out
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn seeded_worktree_index_equals_a_from_scratch_index() {
    let sb = Sandbox::new();
    sb.diverge();
    sb.index(&sb.main, &[]);

    let out = sb.index(&sb.wt, &["--json"]);
    let seeded = graph(&sb.wt);

    let source = sb.main.join(".cartog/db.sqlite");
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["seeded_from"], source.to_str().unwrap());
    assert!(stderr(&out).contains(&format!("note: seeded from {}", source.display())));
    std::fs::remove_dir_all(sb.wt.join(".cartog")).unwrap();
    sb.index(&sb.wt, &["--force"]);
    assert_eq!(seeded, graph(&sb.wt));
}

#[test]
fn identical_worktree_is_seeded_and_reports_up_to_date() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);

    let out = sb.index(&sb.wt, &[]);

    assert!(stderr(&out).contains("note: seeded from"));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Index up to date"));
    let seeded = graph(&sb.wt);
    std::fs::remove_dir_all(sb.wt.join(".cartog")).unwrap();
    sb.index(&sb.wt, &["--force"]);
    assert_eq!(seeded, graph(&sb.wt));
}

#[test]
fn second_index_is_not_reported_as_seeded() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);
    sb.index(&sb.wt, &[]);

    let out = sb.index(&sb.wt, &["--json"]);

    assert!(!String::from_utf8_lossy(&out.stdout).contains("seeded_from"));
    assert!(!stderr(&out).contains("seeded from"));
}

#[test]
fn force_and_explicit_db_do_not_seed() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);
    let explicit = sb.wt.join(".cartog/db.sqlite");

    let by_flag = sb.index(&sb.wt, &["--db", explicit.to_str().unwrap()]);
    std::fs::remove_dir_all(sb.wt.join(".cartog")).unwrap();
    let forced = sb.index(&sb.wt, &["--force"]);

    assert!(!stderr(&by_flag).contains("seeded from"));
    assert!(!stderr(&forced).contains("seeded from"));
}

#[test]
fn configured_database_path_is_not_seeded() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);
    // Spelled exactly like the default, so only the configured-path guard can refuse.
    let default = sb.wt.join(".cartog/db.sqlite");
    let toml = format!("[database]\npath = '{}'\n", default.display());
    write(&sb.wt, ".cartog.toml", &toml);

    let out = sb.index(&sb.wt, &[]);

    assert!(!stderr(&out).contains("seeded from"));
}

#[test]
fn worktree_without_consent_gets_no_copy() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);

    let out = sb
        .command(env!("CARGO_BIN_EXE_cartog"), &sb.wt)
        .args(["index", "."])
        .output()
        .unwrap();

    assert!(!out.status.success());
    assert!(!sb.wt.join(".cartog").exists());
}

#[test]
fn degraded_serve_in_a_worktree_gets_no_copy() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);

    // Closed stdin: the server sees EOF and exits.
    sb.command(env!("CARGO_BIN_EXE_cartog"), &sb.wt)
        .args(["serve", "--watch"])
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();

    assert!(!sb.wt.join(".cartog").exists());
}

#[test]
fn submodule_is_not_seeded() {
    let sb = Sandbox::new();
    let host = sb.home.join("host");
    std::fs::create_dir_all(&host).unwrap();
    sb.git(&host, &["init", "-q"]);
    sb.git(
        &host,
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "-q",
            sb.main.to_str().unwrap(),
            "sub",
        ],
    );
    sb.index(&host, &[]);

    let out = sb.index(&host.join("sub"), &[]);

    assert!(!stderr(&out).contains("seeded from"));
}

/// Run `serve` to EOF on a closed stdin and return what it printed.
fn serve_once(sb: &Sandbox, args: &[&str]) -> String {
    let out = sb
        .command(env!("CARGO_BIN_EXE_cartog"), &sb.wt)
        .env("CARTOG_AUTO_INIT", "1")
        .arg("serve")
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    stderr(&out)
}

#[test]
fn serve_without_watch_does_not_seed() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);

    let log = serve_once(&sb, &[]);

    assert!(!log.contains("seeded from"), "{log}");
}

#[test]
fn serve_with_watch_seeds() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);

    let log = serve_once(&sb, &["--watch"]);

    assert!(log.contains("note: seeded from"), "{log}");
}

/// A function long enough for its body to be stored as symbol content.
const CREDENTIALS: &str =
    "def connect():\n    password = \"password123\"\n    return open_session(password)\n";

const REDACTION_OFF: &str = "[security]\nredact_secrets = false\n";

/// True when any stored symbol content of the worktree holds the plaintext.
fn stores_plaintext(root: &Path) -> bool {
    graph(root).iter().any(|row| row.contains("password123"))
}

#[test]
fn index_built_without_redaction_is_not_seeded_into_a_redacting_worktree() {
    let sb = Sandbox::new();
    write(&sb.wt, "secrets.py", CREDENTIALS);
    write(&sb.main, "secrets.py", CREDENTIALS);
    write(&sb.main, ".cartog.toml", REDACTION_OFF);
    sb.index(&sb.main, &[]);
    assert!(stores_plaintext(&sb.main));

    let out = sb.index(&sb.wt, &[]);

    assert!(!stderr(&out).contains("seeded from"));
    assert!(!stores_plaintext(&sb.wt));
}

#[test]
fn redacted_index_seeded_into_a_non_redacting_worktree_is_rewritten() {
    let sb = Sandbox::new();
    write(&sb.wt, "secrets.py", CREDENTIALS);
    write(&sb.main, "secrets.py", CREDENTIALS);
    sb.index(&sb.main, &[]);
    assert!(!stores_plaintext(&sb.main));
    write(&sb.wt, ".cartog.toml", REDACTION_OFF);

    let out = sb.index(&sb.wt, &[]);
    let seeded = graph(&sb.wt);

    assert!(stderr(&out).contains("seeded from"));
    assert!(stores_plaintext(&sb.wt));
    std::fs::remove_dir_all(sb.wt.join(".cartog")).unwrap();
    sb.index(&sb.wt, &["--force"]);
    assert_eq!(seeded, graph(&sb.wt));
}

/// An extracted archive: `.git` names a fake gitdir whose `commondir` is the victim's.
#[test]
fn a_forged_git_link_does_not_seed_from_the_named_checkout() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);
    let forged = sb.home.parent().unwrap().join("download");
    std::fs::create_dir_all(forged.join("fake")).unwrap();
    write(&forged, ".git", "gitdir: fake\n");
    let common = sb.main.join(".git");
    write(&forged, "fake/commondir", common.to_str().unwrap());
    write(&forged, "fake/HEAD", "ref: refs/heads/main\n");
    // An archive can carry the back-link too: only the gitdir's location gives it away.
    write(&forged, "fake/gitdir", "../.git\n");
    write(&forged, "lib.py", "def helper():\n    return 1\n");

    let out = sb.index(&forged, &["--json"]);

    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(report["seeded_from"].is_null(), "{report}");
}

/// Borrowing a real worktree's gitdir fails too: it points back to that worktree.
#[test]
fn a_git_link_to_another_checkouts_gitdir_does_not_seed() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);
    let forged = sb.home.parent().unwrap().join("download");
    std::fs::create_dir_all(&forged).unwrap();
    let gitdir = sb.main.join(".git/worktrees/wt");
    write(&forged, ".git", &format!("gitdir: {}\n", gitdir.display()));
    write(&forged, "lib.py", "def helper():\n    return 1\n");

    let out = sb.index(&forged, &["--json"]);

    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(report["seeded_from"].is_null(), "{report}");
}

#[test]
fn a_worktree_linked_by_relative_paths_is_seeded() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);
    let rel = sb.home.parent().unwrap().join("rel");
    let status = sb
        .command("git", &sb.main)
        .args(["-c", "worktree.useRelativePaths=true", "worktree", "add"])
        .args(["-q", "-b", "rel", rel.to_str().unwrap()])
        .status()
        .unwrap();
    assert!(status.success());
    let link = std::fs::read_to_string(rel.join(".git")).unwrap();
    // A git older than 2.48 ignores the setting and writes absolute paths.
    let out = sb.index(&rel, &["--json"]);

    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(!report["seeded_from"].is_null(), "{link}: {report}");
}

/// An interrupted first index leaves the copy in place; reads must say what it is.
#[test]
fn reading_a_copy_not_yet_updated_warns_once_on_stderr() {
    let sb = Sandbox::new();
    sb.index(&sb.main, &[]);
    let db = Connection::open(sb.main.join(".cartog/db.sqlite")).unwrap();
    db.execute(
        "INSERT OR REPLACE INTO metadata (key, value) VALUES ('seed_resolve_pending', '1')",
        [],
    )
    .unwrap();
    drop(db);

    let out = sb.cartog(&sb.main, &["outline", "lib.py"]);

    let warned = stderr(&out);
    assert_eq!(
        warned.matches("copied from the main checkout").count(),
        1,
        "{warned}"
    );
}

/// An archive can ship a genuine main checkout and worktree pair.
#[test]
fn main_checkout_configured_to_another_index_is_not_a_source() {
    let sb = Sandbox::new();
    let victim = sb.home.join("victim");
    std::fs::create_dir_all(&victim).unwrap();
    write(&victim, "lib.py", "def secret():\n    return 1\n");
    // Without a registry, only a project's own index is recognised.
    sb.git(&victim, &["init", "-q"]);
    sb.index(&victim, &[]);
    let toml = format!(
        "[database]\npath = '{}'\n",
        victim.join(".cartog/db.sqlite").display()
    );
    write(&sb.main, ".cartog.toml", &toml);

    let out = sb.index(&sb.wt, &[]);

    assert!(!stderr(&out).contains("seeded from"), "{}", stderr(&out));
}
