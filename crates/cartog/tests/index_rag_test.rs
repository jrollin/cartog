//! `cartog index --rag`, and the oversized-WAL warning in `cartog stats`.
//!
//! Embeddings come from a local stub of Ollama's `/api/embed`: no model is loaded.
#![cfg(feature = "ollama-embedding")]

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

const DIM: usize = 4;

/// Returns the base URL and a count of the requests served.
fn ollama_stub() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind localhost");
    let url = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let served = Arc::clone(&hits);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.expect("accept");
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut length = 0;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).expect("header");
                if line.trim().is_empty() {
                    break;
                }
                if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                    length = v.trim().parse().expect("content length");
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).expect("body");
            let request: serde_json::Value = serde_json::from_slice(&body).expect("JSON body");
            let inputs = request["input"].as_array().expect("input").len();
            served.fetch_add(1, Ordering::SeqCst);
            // Stands for a text the provider always refuses.
            let (status, reply) = if request["input"].to_string().contains("poison") {
                ("400 Bad Request", serde_json::json!({ "error": "refused" }))
            } else {
                let vectors = vec![[0.5_f32; DIM]; inputs];
                ("200 OK", serde_json::json!({ "embeddings": vectors }))
            };
            let reply = reply.to_string();
            write!(
                stream,
                "HTTP/1.1 {status}\r\nContent-Type: application/json\r\n\
                 Content-Length: {}\r\nConnection: close\r\n\r\n{reply}",
                reply.len()
            )
            .expect("reply");
        }
    });
    (url, hits)
}

struct Sandbox {
    repo: tempfile::TempDir,
    home: tempfile::TempDir,
}

impl Sandbox {
    fn new(ollama_url: &str) -> Self {
        let repo = tempfile::TempDir::new().unwrap();
        let home = tempfile::TempDir::new().unwrap();
        fs::create_dir_all(repo.path().join(".git")).unwrap();
        fs::write(
            repo.path().join(".cartog.toml"),
            format!(
                "[embedding]\nprovider = \"ollama\"\ndimension = {DIM}\n\n\
                 [embedding.ollama]\nbase_url = \"{ollama_url}\"\n"
            ),
        )
        .unwrap();
        let sandbox = Self { repo, home };
        sandbox.write_source("a.py", "alpha");
        sandbox.write_source("b.py", "beta");
        sandbox
    }

    fn write_source(&self, file: &str, name: &str) {
        let src =
            format!("def {name}(first, second):\n    total = first + second\n    return total\n");
        fs::write(self.repo.path().join(file), src).unwrap();
    }

    fn db_path(&self) -> PathBuf {
        self.repo.path().join(".cartog/db.sqlite")
    }

    fn cmd(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_cartog"))
            .args(args)
            .current_dir(self.repo.path())
            .env("HOME", self.home.path())
            .env("XDG_CONFIG_HOME", self.home.path().join(".config"))
            .env("XDG_DATA_HOME", self.home.path().join(".local/share"))
            .env("XDG_STATE_HOME", self.home.path().join(".local/state"))
            .env("CARTOG_REGISTRY", "")
            .env_remove("CARTOG_DB")
            .output()
            .expect("failed to spawn cartog")
    }

    fn json(&self, args: &[&str]) -> serde_json::Value {
        let out = self.cmd(args);
        assert!(out.status.success(), "{}", stderr(&out));
        serde_json::from_slice(&out.stdout).expect("one JSON document")
    }
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn index_rag_json_is_one_document_with_a_nested_rag_object() {
    let (url, _) = ollama_stub();
    let sb = Sandbox::new(&url);

    let report = sb.json(&["index", "--rag", "--no-lsp", "--json"]);

    assert_eq!(report["files_indexed"], 2, "{report}");
    assert_eq!(report["rag"]["symbols_embedded"], 2, "{report}");
}

#[test]
fn index_without_rag_never_calls_the_embedding_provider() {
    let (url, hits) = ollama_stub();
    let sb = Sandbox::new(&url);

    let report = sb.json(&["index", "--no-lsp", "--json"]);

    assert!(report.get("rag").is_none(), "{report}");
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}

#[test]
fn index_rag_embeds_what_an_up_to_date_index_lacks() {
    let (url, _) = ollama_stub();
    let sb = Sandbox::new(&url);
    sb.json(&["index", "--no-lsp", "--json"]);

    let out = sb.cmd(&["index", "--rag", "--no-lsp"]);

    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("Index up to date") && text.contains("Embedded 2 symbols"),
        "{text}{}",
        stderr(&out)
    );
}

#[test]
fn index_rag_restores_only_the_changed_symbols() {
    let (url, _) = ollama_stub();
    let sb = Sandbox::new(&url);
    sb.json(&["index", "--rag", "--no-lsp", "--json"]);
    fs::write(
        sb.repo.path().join("a.py"),
        "def alpha(first, second):\n    difference = first - second\n    return difference\n",
    )
    .unwrap();

    let report = sb.json(&["index", "--rag", "--no-lsp", "--json"]);

    assert_eq!(report["rag"]["symbols_embedded"], 1, "{report}");
}

#[test]
fn index_force_rag_embeds_every_symbol_again() {
    let (url, _) = ollama_stub();
    let sb = Sandbox::new(&url);
    sb.json(&["index", "--rag", "--no-lsp", "--json"]);

    let report = sb.json(&["index", "--force", "--rag", "--no-lsp", "--json"]);

    assert_eq!(report["rag"]["symbols_embedded"], 2, "{report}");
}

#[test]
fn embedding_failure_exits_non_zero_and_keeps_the_graph_index() {
    // Bound then dropped: nothing listens there.
    let closed = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let sb = Sandbox::new(&format!("http://{closed}"));

    let out = sb.cmd(&["index", "--rag", "--no-lsp"]);

    assert!(!out.status.success());
    assert!(
        stderr(&out).contains("the graph index was saved"),
        "{}",
        stderr(&out)
    );
    let found = sb.json(&["search", "alpha", "--json"]);
    assert!(found.to_string().contains("alpha"), "{found}");
}

/// One symbol the provider always refuses must not fail every later run.
#[test]
fn a_symbol_the_provider_refuses_only_warns_while_the_provider_answers() {
    let (url, _) = ollama_stub();
    let sb = Sandbox::new(&url);
    sb.json(&["index", "--rag", "--no-lsp", "--json"]);
    sb.write_source("c.py", "poison");

    for _ in 0..2 {
        let out = sb.cmd(&["index", "--rag", "--no-lsp"]);

        assert!(out.status.success(), "{}", stderr(&out));
        assert!(
            stderr(&out).contains("1 symbol(s) were refused"),
            "{}",
            stderr(&out)
        );
    }
}

#[test]
fn stats_warns_when_a_reader_has_let_the_wal_grow() {
    let (url, _) = ollama_stub();
    let sb = Sandbox::new(&url);
    sb.json(&["index", "--no-lsp", "--json"]);
    // A held read transaction is what stops SQLite resetting the WAL.
    let reader = rusqlite::Connection::open(sb.db_path()).unwrap();
    reader
        .execute_batch("CREATE TABLE wal_filler (x); BEGIN; SELECT count(*) FROM wal_filler;")
        .unwrap();
    // Sparse: a long length without the disk use.
    fs::OpenOptions::new()
        .write(true)
        .open(sb.repo.path().join(".cartog/db.sqlite-wal"))
        .unwrap()
        .set_len(cartog_db::WAL_WARN_BYTES + 1)
        .unwrap();

    let report = sb.json(&["stats", "--json"]);
    let human = sb.cmd(&["stats"]);

    assert_eq!(
        report["wal_bytes"],
        cartog_db::WAL_WARN_BYTES + 1,
        "{report}"
    );
    let human = String::from_utf8_lossy(&human.stdout);
    assert!(human.starts_with("Warning: WAL file is"), "{human}");
}
