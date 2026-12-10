//! `cartog serve` must exit promptly on SIGTERM even while a blocking tool task
//! is stuck: dropping a tokio runtime otherwise waits on every running
//! `spawn_blocking` task, so a wedged index pass kept the process alive.
#![cfg(all(unix, feature = "lsp"))]

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

fn cartog_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_cartog"))
}

/// Mirrors `SERVE_SHUTDOWN_GRACE` in `main.rs` (bin-private, so not importable).
const SHUTDOWN_GRACE: Duration = Duration::from_secs(3);

/// A project whose only LSP server never answers, so the index pass stalls in
/// `spawn_blocking`. The server touches `marker` first, proving the stall began.
fn fixture(home: &Path, marker: &Path) -> PathBuf {
    let project = home.join("project");
    std::fs::create_dir_all(&project).expect("project dir");
    std::fs::write(project.join("main.py"), "def main():\n    helper()\n").expect("main.py");
    // The mute server outlives the stall window, then exits on its own so an
    // orphan cannot linger once the serve process is gone.
    let script = format!("touch '{}'; exec sleep 15", marker.display());
    std::fs::write(
        project.join(".cartog.toml"),
        format!("[lsp.python]\ncommand = [\"sh\", \"-c\", {script:?}]\n"),
    )
    .expect("write config");
    project
}

fn spawn_serve(project: &Path, home: &Path) -> Child {
    Command::new(cartog_bin())
        .arg("serve")
        .current_dir(project)
        .env("CARTOG_SINGLE_WRITER", "0")
        .env("CARTOG_NO_UPDATE_CHECK", "1")
        .env("HOME", home)
        .env("XDG_STATE_HOME", home.join("state"))
        .env("XDG_DATA_HOME", home.join("data"))
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("CARTOG_REGISTRY", "")
        // A developer's shell must not redirect the DB, force init, or reshape the LSP pass.
        .env_remove("CARTOG_DB")
        .env_remove("CARTOG_AUTO_INIT")
        .env_remove("CARTOG_JOBS")
        .env_remove("CARTOG_LSP_MAX_SERVERS")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn cartog serve")
}

/// Forwards stdout lines over a channel so every read can carry a deadline.
fn line_reader(stdout: ChildStdout) -> Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        loop {
            let mut line = String::new();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) if tx.send(line).is_err() => break,
                Ok(_) => {}
            }
        }
    });
    rx
}

fn wait_for(path: &Path, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if path.exists() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

fn wait_for_exit(child: &mut Child, timeout: Duration) -> Option<(Duration, ExitStatus)> {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if let Some(status) = child.try_wait().expect("poll serve") {
            return Some((start.elapsed(), status));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    None
}

#[test]
fn serve_exits_promptly_on_sigterm_with_a_blocking_index_in_flight() {
    let home = tempfile::TempDir::new().expect("tempdir");
    let marker = home.path().join("lsp-started");
    let project = fixture(home.path(), &marker);
    let mut child = spawn_serve(&project, home.path());

    let mut stdin = child.stdin.take().expect("stdin");
    let stdout = line_reader(child.stdout.take().expect("stdout"));
    let init = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"shutdown-test","version":"0"}}}"#;
    writeln!(stdin, "{init}").expect("write initialize");
    // `initialize` is answered before any index work, so a mute server must not
    // hang the test: 30 s matches the stall wait below, far above a cold start.
    let init_timeout = Duration::from_secs(30);
    let reply = stdout.recv_timeout(init_timeout);
    if reply.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    reply.unwrap_or_else(|e| {
        panic!(
            "no initialize reply within {init_timeout:?}: the reply needs only serve startup \
             (no indexing), so this bound, equal to the stall wait, is far above a cold start: {e}"
        )
    });
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","method":"notifications/initialized"}}"#
    )
    .expect("write initialized");
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{{"name":"cartog_index","arguments":{{}}}}}}"#
    )
    .expect("write tools/call");
    stdin.flush().expect("flush");

    let stalled = wait_for(&marker, Duration::from_secs(30));
    if !stalled {
        let _ = child.kill();
        let _ = child.wait();
    }
    assert!(stalled, "the index pass never reached the mute LSP server");

    let status = Command::new("kill")
        .args(["-TERM", &child.id().to_string()])
        .status()
        .expect("run kill");
    assert!(
        status.success(),
        "kill -TERM {} failed: {status}",
        child.id()
    );

    // Fixed: exit within the shutdown grace plus process teardown. Unfixed:
    // measured not exiting within 30 s. Twice the grace leaves a full grace of
    // teardown headroom.
    let bound = SHUTDOWN_GRACE * 2;
    let exited = wait_for_exit(&mut child, Duration::from_secs(30));
    if exited.is_none() {
        let _ = child.kill();
    }
    let _ = child.wait();
    let (elapsed, status) = exited.expect("serve never exited after SIGTERM");
    // Death by the signal's default action would also be "timely".
    assert!(
        status.success(),
        "serve must exit cleanly on SIGTERM, got {status}"
    );
    assert!(
        elapsed < bound,
        "serve took {elapsed:?} to exit after SIGTERM (bound {bound:?}): \
         runtime drop waited on the stalled blocking index task"
    );
}
