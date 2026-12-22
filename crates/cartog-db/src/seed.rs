//! Seeds a linked git worktree's new database from the main checkout's index.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};

use super::{
    read_schema_version, register_sqlite_vec, BUSY_TIMEOUT_MS, CURRENT_SCHEMA_VERSION,
    RESOLVE_PENDING_KEY,
};

const TEMP_INFIX: &str = ".seed-";

// A copy takes seconds; anything older was left by a killed process.
const STALE_TEMP_AGE: Duration = Duration::from_secs(3600);

/// Where to seed a linked worktree's index from. The caller resolves both paths.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeSeed {
    /// The main checkout's database. Opened read-only, never migrated.
    pub source: PathBuf,
    /// The worktree root the target database belongs to.
    pub root: PathBuf,
    /// Whether this run redacts secrets: an unredacted source is then not copied.
    pub redact: bool,
}

impl WorktreeSeed {
    /// Create `target` as a copy of the source index, returning the source path when it did.
    ///
    /// Does nothing when `target` exists or `index_root` is not the worktree root.
    /// Never fails: any error is logged and the caller does an ordinary first index.
    pub fn apply(&self, target: &Path, index_root: &Path) -> Option<PathBuf> {
        let same_root = matches!(
            (index_root.canonicalize(), self.root.canonicalize()),
            (Ok(a), Ok(b)) if a == b
        );
        if !same_root {
            return None;
        }
        match seed_database(self, target) {
            Ok(true) => {
                eprintln!("note: seeded from {}", self.source.display());
                Some(self.source.clone())
            }
            Ok(false) => None,
            Err(e) => {
                tracing::warn!(
                    source = %self.source.display(),
                    target = %target.display(),
                    error = %format!("{e:#}"),
                    "could not seed the worktree index; indexing from scratch"
                );
                None
            }
        }
    }
}

fn sidecar(db: &Path, suffix: &str) -> PathBuf {
    let mut name = db.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// Removes the temp database (and its journal) however seeding ends.
struct TempDb(PathBuf);

impl Drop for TempDb {
    fn drop(&mut self) {
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let _ = std::fs::remove_file(sidecar(&self.0, suffix));
        }
    }
}

fn seed_database(seed: &WorktreeSeed, target: &Path) -> Result<bool> {
    let source = seed.source.as_path();
    // A leftover journal would be replayed onto the published copy.
    let occupied = ["", "-wal", "-shm", "-journal"]
        .iter()
        .any(|s| sidecar(target, s).exists());
    if occupied || !source.is_file() {
        return Ok(false);
    }
    register_sqlite_vec();
    let conn = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .with_context(|| format!("open source index {}", source.display()))?;
    conn.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS.into()))
        .context("set busy timeout on source index")?;
    let schema = read_schema_version(&conn).context("read source schema version")?;
    anyhow::ensure!(
        schema == CURRENT_SCHEMA_VERSION,
        "source schema version {schema} differs from {CURRENT_SCHEMA_VERSION}"
    );
    if seed.redact && !is_redacted(&conn)? {
        tracing::debug!("source index was built without redaction; not seeding");
        return Ok(false);
    }
    if !shares_a_file(&conn, &seed.root)? {
        tracing::debug!("source index has no file present in this worktree; not seeding");
        return Ok(false);
    }

    let dir = target
        .parent()
        .context("target database has no parent directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("create {}", dir.display()))?;
    let prefix = format!(
        "{}{TEMP_INFIX}",
        target.file_name().unwrap_or_default().to_string_lossy()
    );
    remove_stale_temps(dir, &prefix);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let temp = TempDb(dir.join(format!("{prefix}{}-{nanos}", std::process::id())));
    let temp_str = temp.0.to_str().context("temp database path is not UTF-8")?;
    #[cfg(unix)]
    let mode = reserve_temp(&temp.0, source)?;
    conn.execute("VACUUM INTO ?1", params![temp_str])
        .with_context(|| format!("copy {} to {temp_str}", source.display()))?;
    drop(conn);
    adapt_copy(&temp.0)?;
    // The umask may have narrowed the mode at creation.
    #[cfg(unix)]
    std::fs::set_permissions(&temp.0, mode)
        .with_context(|| format!("set permissions on {temp_str}"))?;
    publish(&temp.0, target)
}

/// Create the empty temp file with the source's mode before any row lands in it,
/// so the copy is never more readable than the index it comes from.
#[cfg(unix)]
fn reserve_temp(temp: &Path, source: &Path) -> Result<std::fs::Permissions> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let source_mode = std::fs::metadata(source)
        .with_context(|| format!("read permissions of {}", source.display()))?
        .permissions()
        .mode();
    // Owner read and write are kept: the copy is updated in place.
    let mode = (source_mode & 0o777) | 0o600;
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(temp)
        .with_context(|| format!("create {}", temp.display()))?;
    Ok(std::fs::Permissions::from_mode(mode))
}

/// Missing means unknown, so it counts as unredacted.
fn is_redacted(conn: &Connection) -> Result<bool> {
    let stored: Option<String> = conn
        .query_row(
            "SELECT value FROM metadata WHERE key = 'redact_secrets'",
            [],
            |row| row.get(0),
        )
        .optional()
        .context("read source redaction policy")?;
    Ok(stored.as_deref() == Some("true"))
}

/// Guards the indexer's "refusing to empty the index" bail: an unrelated copy is useless.
fn shares_a_file(conn: &Connection, root: &Path) -> Result<bool> {
    let mut stmt = conn
        .prepare("SELECT path FROM files")
        .context("list source files")?;
    let mut rows = stmt.query([]).context("list source files")?;
    while let Some(row) = rows.next().context("read source file row")? {
        let path: String = row.get(0).context("read source file path")?;
        if root.join(path).is_file() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Drop what is only true of the main checkout.
fn adapt_copy(db: &Path) -> Result<()> {
    let mut conn = Connection::open(db).with_context(|| format!("open copy {}", db.display()))?;
    let tx = conn.transaction().context("begin copy cleanup")?;
    // The git-diff shortcut would skip files the main checkout indexed with
    // uncommitted edits; without `last_commit` content hashes decide.
    tx.execute("DELETE FROM metadata WHERE key = 'last_commit'", [])
        .context("clear last_commit in copy")?;
    tx.execute("DELETE FROM query_log", [])
        .context("clear query_log in copy")?;
    tx.execute(
        "INSERT OR REPLACE INTO metadata (key, value) VALUES (?1, '1')",
        params![RESOLVE_PENDING_KEY],
    )
    .context("mark copy for edge re-resolution")?;
    tx.commit().context("commit copy cleanup")
}

/// Publish without ever replacing a database another process created meanwhile.
pub(crate) fn publish(temp: &Path, target: &Path) -> Result<bool> {
    match std::fs::hard_link(temp, target) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        // Filesystems without hard links.
        Err(_) if !target.exists() => std::fs::rename(temp, target)
            .map(|()| true)
            .with_context(|| format!("publish seeded database at {}", target.display())),
        Err(_) => Ok(false),
    }
}

fn remove_stale_temps(dir: &Path, prefix: &str) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let stale = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > STALE_TEMP_AGE);
        if stale && entry.file_name().to_string_lossy().starts_with(prefix) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}
