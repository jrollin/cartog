//! Tests for git-changed-file detection.

use crate::*;

#[test]
fn test_git_changed_files_no_commit() {
    // When last_commit is None, should return None (first index → full scan)
    let result = git_changed_files(Path::new("."), None);
    assert!(result.is_none());
}

#[test]
fn test_git_changed_files_invalid_commit() {
    // A commit hash that doesn't exist should return None (fallback to hash)
    let result = git_changed_files(
        Path::new("."),
        Some("0000000000000000000000000000000000000000"),
    );
    assert!(result.is_none());
}

#[test]
fn test_git_changed_files_valid_head() {
    // Diffing the working tree against the current HEAD: the result is Some
    // for a valid commit (the set may include uncommitted/untracked files).
    // expect() so the test fails loudly outside a git checkout rather than
    // silently skipping the assertion below.
    let head = git_head_commit(Path::new(".")).expect("test runs inside a git repo");
    let result = git_changed_files(Path::new("."), Some(&head));
    assert!(result.is_some());
}

#[cfg(unix)]
#[test]
fn a_repository_config_cannot_run_a_program_through_fsmonitor() {
    use std::os::unix::fs::PermissionsExt;
    let repo = tempfile::TempDir::new().unwrap();
    let ran = repo.path().join("ran");
    let hook = repo.path().join("hook.sh");
    std::fs::write(&hook, format!("#!/bin/sh\ntouch '{}'\n", ran.display())).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    std::fs::write(repo.path().join("a.py"), "x = 1\n").unwrap();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(repo.path())
            // The developer's own config may sign commits or install hooks.
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_SYSTEM", "/dev/null")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    git(&["init", "-q"]);
    git(&["add", "a.py"]);
    git(&["commit", "-q", "-m", "init"]);
    git(&["config", "core.fsmonitor", hook.to_str().unwrap()]);

    git_recently_changed_files(repo.path(), 1).unwrap();

    assert!(!ran.exists(), "the repository's fsmonitor program ran");
}

/// `canonicalize` on Windows yields `\\?\C:\...`, which git refuses as a working directory.
#[test]
fn git_runs_in_a_root_without_the_windows_verbatim_prefix() {
    let command = crate::git::git_command(Path::new(r"\\?\C:\repo"), &["status"]);

    assert_eq!(command.get_current_dir(), Some(Path::new(r"C:\repo")));
}
