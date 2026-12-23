//! Which database and root one tool call answers from.

use std::borrow::Cow;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use rmcp::ErrorData as McpError;

use cartog_core::printable;
use cartog_db::{Database, DbError, CURRENT_SCHEMA_VERSION};
use cartog_rag::fanout::vector_mismatch;
use cartog_rag::provider::EmbeddingProvider;
use cartog_registry::{Listing, ProjectRow};
use cartog_watch::StaleSnapshot;

use super::path::{canonical, expand_tilde};
use super::resolve_project;
use crate::federation::ENABLE_CODE_ACCESS;
use crate::{
    clamp_text, fit_messages, mcp_err, mcp_max_bytes, normalize_path, CallToolResult, Federation,
    HINT_KEY, SEED_BANNER, SEED_FIX, WARNING_KEY,
};

const DAY_SECS: i64 = 86_400;

/// What a tool call needs from the server, captured before `spawn_blocking`.
pub(crate) struct ToolScope {
    pub(crate) db: Arc<Mutex<Database>>,
    pub(crate) cwd: Arc<Path>,
    pub(crate) db_path: Arc<Path>,
    pub(crate) federated: Federation,
    pub(crate) degraded: bool,
    /// The launch folder has no index of its own but holds indexed projects.
    pub(crate) workspace: bool,
    /// Registry file override; `None` is the machine's default.
    pub(crate) registry: Option<Arc<Path>>,
    pub(crate) stale: Option<StaleSnapshot>,
    pub(crate) empty_hint: Cow<'static, str>,
}

struct Foreign {
    name: String,
    last_indexed: Option<i64>,
}

/// The resolved project of one call.
pub(crate) struct Target {
    db: Arc<Mutex<Database>>,
    /// Folder the index's file paths are relative to.
    pub(crate) root: PathBuf,
    foreign: Option<Foreign>,
    /// A caveat about this answer, shown under the project line.
    note: Option<String>,
    scope: ToolScope,
}

impl ToolScope {
    fn listing(&self) -> Listing {
        match &self.registry {
            Some(path) => cartog_registry::list_projects_at(path, None, CURRENT_SCHEMA_VERSION),
            None => cartog_registry::list_projects(CURRENT_SCHEMA_VERSION),
        }
    }

    /// A degraded server holds an empty placeholder, never a project's database.
    fn is_current(&self, row: &ProjectRow) -> bool {
        !self.degraded
            && !self.db_path.as_os_str().is_empty()
            && cartog_registry::slot_for_db("serve", &row.db_path)
                == cartog_registry::slot_for_db("serve", &self.db_path)
    }

    /// The project root the database sits in, when the launch folder is below it:
    /// the index may have been built from there. Source and git reads never use
    /// it, since `[database] path` can place the database in another checkout.
    fn enclosing_root(&self) -> Option<PathBuf> {
        let db_path = self.cwd.join(&self.db_path);
        let in_dot_cartog = db_path
            .parent()
            .is_some_and(|p| p.file_name().is_some_and(|n| n == ".cartog"));
        if self.db_path.as_os_str().is_empty() || !in_dot_cartog {
            return None;
        }
        let root = canonical(&cartog_registry::infer_root_from_db_path(&db_path));
        (root != *self.cwd && self.cwd.starts_with(&root)).then_some(root)
    }

    fn own(self) -> Target {
        Target {
            db: Arc::clone(&self.db),
            root: self.cwd.to_path_buf(),
            foreign: None,
            note: None,
            scope: self,
        }
    }

    /// Resolve `project` to this server's database or a read-only foreign one.
    ///
    /// Blocking: reads the registry and opens a database.
    pub(crate) fn resolve(self, project: Option<&str>) -> Result<Target, McpError> {
        let Some(arg) = project else {
            return Ok(self.own());
        };
        if !self.federated.reads_code() {
            return Err(mcp_err(format!(
                "`project` needs cross-project access to code, which this server does not have: \
                 {ENABLE_CODE_ACCESS}."
            )));
        }
        let listing = self.listing();
        if !listing.available {
            return Err(mcp_err(
                "`project` needs the project registry, and there is none: nothing has been \
                 indexed on this machine, or CARTOG_REGISTRY is disabled.",
            ));
        }
        let row = resolve_project(arg, &self.cwd, &listing.projects, &|r| self.is_current(r))
            .map_err(mcp_err)?;
        if self.is_current(row) {
            return Ok(self.own());
        }
        let db = Database::open_readonly(&row.db_path).map_err(|e| unreadable(row, &e))?;
        Ok(Target {
            db: Arc::new(Mutex::new(db)),
            root: canonical(&row.root),
            foreign: Some(Foreign {
                name: row.display_name().to_string(),
                last_indexed: row.last_indexed,
            }),
            note: None,
            scope: self,
        })
    }
}

/// The root cause and what fixes it: drift, a deleted file and corruption differ.
fn unreadable(row: &ProjectRow, error: &DbError) -> McpError {
    let root = row.root.display();
    let fix = match error {
        DbError::SchemaDrift { expected, stored } if stored > expected => {
            "A newer cartog wrote it: update this server's cartog.".to_string()
        }
        _ => format!("Re-index it with this cartog version: run `cartog index .` in {root}."),
    };
    let cause = if row.db_path.exists() {
        error.to_string()
    } else {
        format!("the database {} is gone", row.db_path.display())
    };
    mcp_err(printable(&format!(
        "cannot read project '{}' ({root}): {cause}. {fix}",
        row.display_name()
    )))
}

impl Target {
    pub(crate) fn conn(&self) -> Arc<Mutex<Database>> {
        Arc::clone(&self.db)
    }

    /// Set the caveat shown with a foreign answer.
    pub(crate) fn note(&mut self, note: &str) {
        self.note = Some(note.to_string());
    }

    pub(crate) fn is_foreign(&self) -> bool {
        self.foreign.is_some()
    }

    /// The watcher only describes this server's own project.
    pub(crate) fn stale(&self) -> Option<StaleSnapshot> {
        self.scope.stale.filter(|_| !self.is_foreign())
    }

    pub(crate) fn empty_hint(&self) -> Cow<'_, str> {
        if self.is_foreign() {
            Cow::Owned(format!(
                "This project's index is empty. Run `cartog index .` in {}.",
                printable(&self.root.display().to_string())
            ))
        } else {
            Cow::Borrowed(&self.scope.empty_hint)
        }
    }

    /// Turn a `file` argument (root-relative, `~` or absolute) into the stored form.
    pub(crate) fn stored_path(&self, input: &str) -> Result<String, McpError> {
        let expanded = expand_tilde(input);
        let dotted = Path::new(input).components().any(|c| {
            matches!(
                c,
                std::path::Component::CurDir | std::path::Component::ParentDir
            )
        });
        if expanded.is_relative() && !dotted {
            return Ok(input.to_string());
        }
        let root = canonical(&self.root);
        // Lexical for a relative input, so `..` cannot be hidden behind a symlink check.
        let absolute = if expanded.is_relative() {
            normalize_path(&root.join(expanded))
        } else {
            canonical(&expanded)
        };
        // With nothing indexed here, a registered project's file would read as `[]`.
        let unindexed = !self.is_foreign() && (self.scope.degraded || self.scope.workspace);
        match self.index_relative(&absolute, &root)? {
            Some(_) if unindexed && !self.owner_hint(&absolute).is_empty() => {
                Err(mcp_err(format!(
                    "path '{input}' is not in this server's index.{}",
                    self.owner_hint(&absolute)
                )))
            }
            Some(rel) => Ok(rel),
            None => Err(mcp_err(format!(
                "path '{input}' is outside the project directory {}.{}",
                root.display(),
                self.owner_hint(&absolute)
            ))),
        }
    }

    /// `absolute` relative to whichever root the index was built from: the one
    /// whose relative form it holds, launch folder first.
    fn index_relative(&self, absolute: &Path, root: &Path) -> Result<Option<String>, McpError> {
        let enclosing = (!self.is_foreign())
            .then(|| self.scope.enclosing_root())
            .flatten();
        let own = absolute.strip_prefix(root).ok();
        // `repo/a.py` must not match the entry `a.py` when that is the launch folder's file.
        let outer = enclosing
            .as_deref()
            .and_then(|base| absolute.strip_prefix(base).ok())
            .filter(|rel| own.is_some() || !root.join(rel).exists());
        let forms: Vec<String> = own
            .into_iter()
            .chain(outer)
            .map(|rel| rel.to_string_lossy().into_owned())
            .collect();
        if forms.len() > 1 {
            let db = lock_db(&self.db)?;
            for form in &forms {
                let indexed = db
                    .get_file(form)
                    .map_err(|e| mcp_err(format!("cannot look up '{form}' in the index: {e}")))?;
                if indexed.is_some() {
                    return Ok(Some(form.clone()));
                }
            }
        }
        Ok(forms.into_iter().next())
    }

    fn owner_hint(&self, path: &Path) -> String {
        if !self.scope.federated.lists_projects() {
            return String::new();
        }
        let listing = self.scope.listing();
        let owner = listing
            .projects
            .iter()
            .filter(|r| !r.markers.missing)
            .map(|r| (r, canonical(&r.root)))
            .filter(|(_, root)| path.starts_with(root))
            .max_by_key(|(_, root)| root.components().count());
        owner.map_or_else(String::new, |(row, root)| {
            let name = printable(row.display_name());
            if !self.scope.federated.reads_code() {
                return format!(
                    " It belongs to project '{name}'. To read it from here, {ENABLE_CODE_ACCESS}."
                );
            }
            format!(
                " It belongs to project '{name}': pass `project: \"{}\"`.",
                printable(&root.display().to_string())
            )
        })
    }

    /// True when the target's vectors can be compared with `provider`'s queries.
    /// Records why not. Read-only: reconciling a foreign database drops its vectors.
    pub(crate) fn check_vectors(
        &mut self,
        db: &Database,
        provider: &dyn EmbeddingProvider,
    ) -> Result<bool, McpError> {
        if !self.is_foreign() {
            return Ok(true);
        }
        let mine = cartog_rag::fingerprint_of(provider);
        let Some(why) = vector_mismatch(db, &mine).map_err(|e| mcp_err(format!("{e:#}")))? else {
            return Ok(true);
        };
        self.note = Some(format!(
            "Keyword-only search: {}.",
            why.reason(&self.root, "this server")
        ));
        Ok(false)
    }

    /// Say which project answered; paths in the answer are relative to its root.
    pub(crate) fn label(&self, mut result: CallToolResult) -> CallToolResult {
        let Some(foreign) = &self.foreign else {
            return result;
        };
        let root = self.root.display().to_string();
        let mut header = format!(
            "Project {} ({}): file paths are relative to that root. Pass the same `project` on \
             follow-up calls.",
            printable(&foreign.name),
            printable(&root)
        );
        let age = foreign.last_indexed.map(|at| now_secs().saturating_sub(at));
        let days_old = age.map(|secs| secs / DAY_SECS).filter(|days| *days >= 1);
        if let Some(days) = days_old {
            header.push_str(&format!(" Last indexed {days} day(s) ago."));
        }
        if let Some(note) = &self.note {
            header.push_str(&format!("\n{}", printable(note)));
        }
        let body = result
            .content
            .first()
            .and_then(|c| c.as_text())
            .map(|t| t.text.clone())
            .unwrap_or_default();
        // `cartog_index` would index this server's project, not this one.
        let fix = format!("Run `cartog index .` in {} to update it.", printable(&root));
        let refit = |message: String| {
            if message.starts_with(SEED_BANNER) {
                message.replacen(SEED_FIX, &fix, 1)
            } else {
                message
            }
        };
        let body = refit(body);
        let text = clamp_text(format!("{header}\n{body}"), mcp_max_bytes());
        result.content = vec![rmcp::model::ContentBlock::text(text)];
        if let Some(serde_json::Value::Object(map)) = result.structured_content.as_mut() {
            let mut project = serde_json::json!({ "name": foreign.name, "root": root });
            if let Some(note) = &self.note {
                project["note"] = note.clone().into();
            }
            if let Some(days) = days_old {
                project["days_since_indexed"] = days.into();
            }
            if let Some(serde_json::Value::String(hint)) = map.get_mut(HINT_KEY) {
                hint.push_str(" Pass the same `project` on follow-up calls.");
            }
            if let Some(serde_json::Value::String(warning)) = map.get_mut(WARNING_KEY) {
                *warning = refit(std::mem::take(warning));
            }
            map.insert("project".to_string(), project);
        }
        result.structured_content = fit_messages(result.structured_content.take(), mcp_max_bytes());
        result
    }
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

/// Lock a target's database, with the server-wide poisoned-lock message.
pub(crate) fn lock_db(db: &Mutex<Database>) -> Result<MutexGuard<'_, Database>, McpError> {
    db.lock()
        .map_err(|_| mcp_err("internal error: database lock poisoned (server restart required)"))
}
