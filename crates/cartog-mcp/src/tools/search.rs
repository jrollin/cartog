//! MCP search/overview tools: search, search_all, stats, map, changes.

use rmcp::{handler::server::wrapper::Parameters, tool, tool_router, ErrorData as McpError};

use crate::federation::ENABLE_CODE_ACCESS;
use crate::tools::search_semantic::{
    render_semantic, search_all_semantic, SemanticAsk, SEMANTIC_LIMIT,
};
use crate::types::*;
use crate::*;
use cartog_core::{printable, Compact};
use cartog_db::MAX_SEARCH_LIMIT;
use cartog_indexer as indexer;
use cartog_rag::search::KindFilter;

/// How many project names each list in a `cartog_search_all` response carries.
const MAX_NAMED_PROJECTS: usize = 10;
const NO_REGISTRY: &str = "No project registry on this machine, so there are no other projects to \
    search. Nothing has been indexed yet, or CARTOG_REGISTRY is disabled.";
/// Longest `unreadable` entry, so a long root cause cannot eat the response budget.
const MAX_UNREADABLE_CHARS: usize = 200;

#[tool_router(router = search_router, vis = "pub(crate)")]
impl CartogServer {
    /// Search for symbols by name — use this to discover exact names before calling refs/callees/impact.
    #[tool(
        description = "Find symbols by exact or partial name. Use ONLY to get a precise symbol name before calling cartog_refs, cartog_callees, or cartog_impact. Not for: general code discovery (use cartog_rag_search instead — better recall for natural-language queries). Supports prefix and substring matching, case-insensitive. Returns: Symbol[] ranked by centrality (most-referenced first).",
        annotations(
            title = "Search symbols",
            read_only_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema_for::<SymbolList>()
    )]
    pub(crate) async fn cartog_search(
        &self,
        Parameters(params): Parameters<SearchParams>,
    ) -> Result<CallToolResult, McpError> {
        let query = params.query;
        let kind_str = params.kind;
        let file = params.file;
        let limit = params.limit.unwrap_or(30).min(MAX_SEARCH_LIMIT);

        self.on_target(params.project, move |t| {
            if query.is_empty() {
                return Err(mcp_err("query cannot be empty"));
            }

            let kind_filter = kind_str
                .as_deref()
                .map(|s| {
                    s.parse::<cartog_core::SymbolKind>().map_err(|_| {
                        mcp_err(
                            "invalid symbol kind. Valid: function, class, method, variable, import, interface, enum, enum_member, type_alias, trait, module, document, macro, component",
                        )
                    })
                })
                .transpose()?;

            let file = file.map(|f| t.stored_path(&f)).transpose()?;
            let file_filter = file.as_deref();
            debug!(query = %query, kind = ?kind_filter, limit, "search");
            let conn = t.conn();
            let db = lock_db(&conn)?;
            let mut symbols = db
                .search(&query, kind_filter, file_filter, limit)
                .map_err(|e| mcp_err(format!("search failed: {e}")))?;
            if mcp_compact() {
                symbols.compact_in_place();
            }

            let (symbols, omitted) = fit_to_budget(symbols, mcp_list_budget());
            let json = serde_json::to_string_pretty(&symbols)
                .map_err(|e| mcp_err(format!("serialization failed: {e}")))?;
            let structured = serde_json::to_value(SymbolList { results: symbols }).ok();
            tool_response(&db, &t.empty_hint(), json, structured, "cartog_search", omitted, t.stale())
        })
        .await
    }

    /// Index statistics summary.
    #[tool(
        description = "Show index health: file count, symbol count, edge count, and edge resolution buckets. Use to verify the index is built and check coverage. Not for: finding code (use cartog_search or cartog_rag_search). Returns: {num_files, num_symbols, num_edges, num_resolved, num_unresolvable, num_external, languages, symbol_kinds, role, watcher_active, plugin_pin?, update_command?, wal_bytes?}. wal_bytes appears only when the WAL file is abnormally large. plugin_pin/update_command appear only when this binary is older than the installed Claude Code plugin's pin. num_external counts edges whose LSP-resolved target lives outside the indexed root (stdlib, deps, node_modules).",
        annotations(title = "Index stats", read_only_hint = true, open_world_hint = false),
        output_schema = output_schema_for::<StatsResult>()
    )]
    pub(crate) async fn cartog_stats(
        &self,
        Parameters(params): Parameters<StatsParams>,
    ) -> Result<CallToolResult, McpError> {
        let role = self.role.load();
        let watcher_active = self
            .watcher_active
            .load(std::sync::atomic::Ordering::Relaxed);
        let degraded = self.is_degraded();
        // Already `None` when degraded: an unconfigured project gets no drift output.
        let behind = self.behind_plugin_pin().cloned();
        let workspace = self.workspace_advice();

        self.on_target(params.project, move |t| {
            debug!("stats");
            let conn = t.conn();
            let db = lock_db(&conn)?;
            let stats = db
                .stats()
                .map_err(|e| mcp_err(format!("stats query failed: {e}")))?;
            let foreign = t.is_foreign();
            let empty = stats.num_files == 0;
            let workspace = workspace.filter(|_| empty && !foreign);
            let behind = behind.filter(|_| !foreign);

            // Read before `log_tool_query`: a write may reset the WAL.
            let wal_bytes = db.wal_size_bytes();
            let wal_warning = cartog_db::wal_size_warning(wal_bytes);

            // `watcher_active=false` on a Primary means either the user did not
            // request `--watch`, or a post-promotion watcher spawn failed (e.g.,
            // another live `cartog watch` holds the watch slot, or notify install
            // failed). The user can distinguish the cases by whether they passed
            // `--watch`.
            let result = StatsResult {
                stats,
                role,
                watcher_active,
                degraded: degraded && !foreign,
                plugin_pin: behind.as_ref().map(|p| p.version.clone()),
                update_command: behind.map(|p| p.update_command),
                wal_bytes: wal_warning.is_some().then_some(wal_bytes),
            };
            let mut value = serde_json::to_value(&result)
                .map_err(|e| mcp_err(format!("serialization failed: {e}")))?;
            // Both describe this server, not another project.
            if foreign {
                if let Some(map) = value.as_object_mut() {
                    map.remove("role");
                    map.remove("watcher_active");
                }
            }
            let json = if foreign {
                serde_json::to_string_pretty(&value)
            } else {
                serde_json::to_string_pretty(&result)
            }
            .map_err(|e| mcp_err(format!("serialization failed: {e}")))?;
            let seeded = seed_banner(&db).unwrap_or_default();
            let warnings = [
                seeded.trim_end(),
                wal_warning.as_deref().unwrap_or_default(),
            ];
            let structured = with_message(Some(value), WARNING_KEY, warnings.join(" ").trim());
            // cartog_stats bypasses tool_response_named so it must log itself
            // — otherwise MCP-side stats calls disappear from
            // `cartog stats --savings`. Skip the write when degraded (the
            // in-memory placeholder is discarded; logging is pointless noise).
            // A foreign database is read-only, so nothing is logged there.
            if !degraded || foreign {
                log_tool_query(&db, "cartog_stats");
            }
            // Lead with a plain-text degraded banner so a human reading the
            // tool result sees the "no index yet" state, not just empty counts.
            if let Some(advice) = workspace {
                let structured = with_message(structured, HINT_KEY, &advice);
                return Ok(success_result(format!("{advice}\n{json}"), structured));
            }
            if foreign {
                if empty {
                    let hint = t.empty_hint();
                    let structured = with_message(structured, HINT_KEY, &hint);
                    return Ok(success_result(
                        format!("{seeded}{hint}\n{json}"),
                        structured,
                    ));
                }
                let warning = wal_warning.map_or_else(String::new, |w| format!("warning: {w}\n"));
                return Ok(success_result(
                    format!("{seeded}{warning}{json}"),
                    structured,
                ));
            }
            if degraded {
                // Mirrors `refuse_if_degraded`: deliberately does not claim the
                // config is *absent*. A present but rejected `.cartog.toml` also
                // lands here, and this is the most-read of the degraded surfaces
                // (a read tool an agent calls freely), so claiming absence sends
                // the agent after `cartog init`, which cannot fix a broken file.
                let banner = "no index yet — this project has no usable .cartog.toml and was \
                    not indexed. Run `cartog init` to opt in (the index loads on the next \
                    Claude Code launch), or set CARTOG_AUTO_INIT=1. If a .cartog.toml does \
                    exist, check stderr for the config error it reported — fix that and \
                    relaunch.";
                let structured = with_message(structured, HINT_KEY, banner);
                return Ok(success_result(format!("{banner}\n{json}"), structured));
            }
            let text = match wal_warning {
                Some(w) => format!("warning: {w}\n{json}"),
                None => json,
            };
            Ok(success_result(format!("{seeded}{text}"), structured))
        })
        .await
    }

    /// Codebase orientation: file list + top symbols by centrality.
    #[tool(
        description = "Orient yourself in an unfamiliar codebase. Returns the full file list plus the top N symbols ranked by reference count (most-used definitions first). Use as the FIRST call when dropped into a new repo, before search or refs. Not for: locating a specific symbol (use cartog_search), or fetching one file's structure (use cartog_outline). Returns: {files: string[], top_symbols: Symbol[]}.",
        annotations(title = "Codebase map", read_only_hint = true, open_world_hint = false),
        output_schema = output_schema_for::<MapResult>()
    )]
    pub(crate) async fn cartog_map(
        &self,
        Parameters(params): Parameters<MapParams>,
    ) -> Result<CallToolResult, McpError> {
        let limit = params.limit.unwrap_or(50);

        self.on_target(params.project, move |t| {
            debug!(limit, "map");
            let conn = t.conn();
            let db = lock_db(&conn)?;
            let files = db
                .all_files()
                .map_err(|e| mcp_err(format!("files query failed: {e}")))?;
            let mut top_symbols = db
                .top_symbols(limit)
                .map_err(|e| mcp_err(format!("top_symbols query failed: {e}")))?;
            if mcp_compact() {
                top_symbols.compact_in_place();
            }

            let (top_symbols, omitted) = fit_to_budget(top_symbols, mcp_list_budget());
            let result = MapResult { files, top_symbols };

            let json = serde_json::to_string_pretty(&result)
                .map_err(|e| mcp_err(format!("serialization failed: {e}")))?;
            let structured = serde_json::to_value(&result).ok();
            tool_response(
                &db,
                &t.empty_hint(),
                json,
                structured,
                "cartog_map",
                omitted,
                t.stale(),
            )
        })
        .await
    }

    /// Show symbols affected by recent git changes.
    #[tool(
        description = "Show what changed recently. Symbols affected by the last N git commits plus working-tree changes. Use when asked 'what changed?', 'what did I modify?', or to understand recent code activity before a review. Not for: arbitrary git diffs (use Bash with `git diff`). Returns: {changed_files: string[], symbols: Symbol[]}.",
        annotations(
            title = "Recent changes",
            read_only_hint = true,
            open_world_hint = false
        ),
        output_schema = output_schema_for::<cartog_core::ChangesResult>()
    )]
    pub(crate) async fn cartog_changes(
        &self,
        Parameters(params): Parameters<ChangesParams>,
    ) -> Result<CallToolResult, McpError> {
        let commits = params.commits.unwrap_or(5);
        let kind_str = params.kind;

        self.on_target(params.project, move |t| {
            let kind_filter = kind_str
                .as_deref()
                .map(|s| {
                    s.parse::<cartog_core::SymbolKind>().map_err(|_| {
                        mcp_err(
                            "invalid symbol kind. Valid: function, class, method, variable, import, interface, enum, enum_member, type_alias, trait, module, document, macro, component",
                        )
                    })
                })
                .transpose()?;

            debug!(commits, kind = ?kind_filter, "changes");

            let changed_files = if t.is_foreign() {
                t.note("Unstaged edits in that project are not listed: reading them would run its git filters.");
                indexer::git_recently_changed_files_foreign(&t.root, commits)
            } else {
                indexer::git_recently_changed_files(&t.root, commits)
            }
                .map_err(|e| mcp_err(format!("git changes failed: {e}")))?;

            let conn = t.conn();
            let db = lock_db(&conn)?;
            let mut symbols = db
                .symbols_for_files(&changed_files, kind_filter)
                .map_err(|e| mcp_err(format!("symbols query failed: {e}")))?;
            if mcp_compact() {
                symbols.compact_in_place();
            }

            let (symbols, omitted) = fit_to_budget(symbols, mcp_list_budget());
            let result = cartog_core::ChangesResult {
                changed_files,
                symbols,
            };

            let json = serde_json::to_string_pretty(&result)
                .map_err(|e| mcp_err(format!("serialization failed: {e}")))?;
            let structured = serde_json::to_value(&result).ok();
            tool_response(&db, &t.empty_hint(), json, structured, "cartog_changes", omitted, t.stale())
        })
        .await
    }
}

#[tool_router(router = search_all_router, vis = "pub(crate)")]
impl CartogServer {
    /// Federated exact-symbol search across the machine's other projects.
    ///
    /// Gated by **neither** `refuse_if_degraded` nor `refuse_if_read_only`, for
    /// the same reason as `cartog_list_projects`: it never touches *this*
    /// project's index. It reads the registry, then opens each selected
    /// project's database **read-only** — a registry row grants discovery, not
    /// write access, and the read-only open is the enforcement rather than a
    /// convention. A degraded server is exactly when searching the projects
    /// that *are* indexed matters most.
    ///
    /// Unlike `cartog_list_projects`, this **does** open foreign databases, so
    /// its cost scales with the number of projects queried. Every eligible one is
    /// queried unless `max_projects` or the `under`/`lang` filters narrow it.
    #[tool(
        description = "Search the OTHER cartog-indexed projects on this machine (never the \
                       current one — use cartog_search or cartog_rag_search for that). By \
                       default it finds a symbol by name: a sibling service, a shared library. \
                       Set `semantic: true` for a natural-language question when the project is \
                       unknown ('which repo handles canary rollouts?'), then drill in by passing \
                       the matching project's db_path as `project` to the other cartog tools. Narrow \
                       with `under` (a directory subtree) or `lang`. Results are grouped per \
                       project and ranked within it — cross-project relevance is NOT comparable, \
                       so there is no merged ranking. semantic=true orders the projects by their \
                       closest vector match (a heuristic) and shows the best 10; projects without \
                       comparable embeddings are searched by keywords and listed after. Every \
                       eligible project is searched unless max_projects caps it. Returns: \
                       {registry_available, projects[{name, root, db_path, symbols[] | \
                       results[]}], queried}.",
        annotations(
            title = "Search all projects",
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            // Reads only local databases this machine already wrote.
            open_world_hint = false
        ),
        output_schema = output_schema_for::<SearchAllResult>()
    )]
    pub(crate) async fn cartog_search_all(
        &self,
        Parameters(params): Parameters<SearchAllParams>,
    ) -> Result<CallToolResult, McpError> {
        // The server's working directory means nothing to the caller.
        if let Some(under) = params.under.as_deref() {
            if !under.starts_with('~') && !Path::new(under).is_absolute() {
                return Err(mcp_err(format!(
                    "`under` must be an absolute directory or start with `~`, got '{under}'"
                )));
            }
        }
        let db_path = self.db_path.clone();
        let registry = self.registry.clone();
        let federation = self.federation();
        let provider = Arc::clone(&self.embedding_provider);
        tokio::task::spawn_blocking(move || {
            debug!("search_all: {}", params.query);
            let semantic = params.semantic.unwrap_or(false);
            if semantic && !federation.reads_code() {
                return Err(mcp_err(format!(
                    "`semantic: true` returns other projects' code, which this server has no \
                     access to: {ENABLE_CODE_ACCESS}. Without `semantic`, the search matches \
                     symbol names."
                )));
            }
            if params.query.is_empty() {
                return Err(mcp_err("query cannot be empty"));
            }
            let kind = params
                .kind
                .as_deref()
                .filter(|s| !(semantic && *s == "all"))
                .map(|s| {
                    s.parse::<cartog_core::SymbolKind>()
                        .map_err(|_| mcp_err("invalid symbol kind"))
                })
                .transpose()?;
            let default_limit = if semantic { SEMANTIC_LIMIT } else { 10 };
            let limit = params.limit.unwrap_or(default_limit).min(MAX_SEARCH_LIMIT);

            let version = cartog_db::CURRENT_SCHEMA_VERSION;
            let listing = match &registry {
                Some(path) => cartog_registry::list_projects_at(path, None, version),
                None => cartog_registry::list_projects(version),
            };
            if !listing.available {
                // A distinct, honest answer: there is no registry, which is not
                // the same as "no other project matched".
                let none = SearchAllResult {
                    hint: Some(NO_REGISTRY.to_string()),
                    ..Default::default()
                };
                let structured = serde_json::to_value(&none).ok();
                return Ok(success_result(format!("{NO_REGISTRY}\n"), structured));
            }

            let (candidates, skipped) = select_fanout_candidates(
                listing.projects,
                &db_path,
                params.under.as_deref(),
                params.lang.as_deref(),
                params.max_projects,
            );
            let queried = candidates.len();

            if semantic {
                let all_kinds = params.kind.as_deref() == Some("all");
                let ask = SemanticAsk {
                    query: &params.query,
                    kind: match kind {
                        Some(kind) => KindFilter::Exact(kind),
                        None if all_kinds => KindFilter::All,
                        None => KindFilter::CodeOnly,
                    },
                    limit,
                };
                return search_all_semantic(&ask, &provider, candidates, skipped);
            }

            let mut projects = Vec::new();
            let mut unreadable = Vec::new();
            for row in candidates {
                match query_project(&row, &params.query, kind, limit, federation) {
                    Ok(symbols) if symbols.is_empty() => {}
                    Ok(symbols) => projects.push(ProjectMatches {
                        name: row.display_name().to_string(),
                        root: row.root.display().to_string(),
                        db_path: row.db_path.display().to_string(),
                        description: row.description.as_ref().map(|d| d.text.clone()),
                        description_source: row
                            .description
                            .as_ref()
                            .map(|d| d.source.as_str().to_string()),
                        symbols,
                        ..Default::default()
                    }),
                    // Carry the root cause: schema drift, a corrupt file, an
                    // EACCES and a SQLITE_BUSY need different fixes, so one
                    // guessed cause sends the reader after the wrong one.
                    Err(e) => {
                        unreadable.push(format!("{}: {}", row.display_name(), e.root_cause()))
                    }
                }
            }

            let mut result = assemble_search_all(projects, unreadable, skipped, queried);
            result.hint = search_all_hint(&result, federation).map(str::to_string);
            let text = render_search_all(&result, &params.query, federation);
            let structured = serde_json::to_value(&result).ok();
            Ok(success_result(text, structured))
        })
        .await
        .map_err(|e| mcp_err(format!("search_all task panicked: {e}")))?
    }
}

/// Bound every list and trim matched projects to the response budget.
///
/// `success_result` never re-clamps `structuredContent` (cf. PR #151), so this
/// element-level trim is its only bound.
pub(crate) fn assemble_search_all(
    projects: Vec<ProjectMatches>,
    unreadable: Vec<String>,
    skipped: Vec<String>,
    queried: usize,
) -> SearchAllResult {
    let base = SearchAllResult::default();
    assemble_into(base, projects, unreadable, skipped, queried)
}

/// [`assemble_search_all`] over an envelope that already carries the semantic fields.
pub(crate) fn assemble_into(
    base: SearchAllResult,
    projects: Vec<ProjectMatches>,
    mut unreadable: Vec<String>,
    mut skipped: Vec<String>,
    queried: usize,
) -> SearchAllResult {
    let unreadable_omitted = unreadable.len().saturating_sub(MAX_NAMED_PROJECTS);
    unreadable.truncate(MAX_NAMED_PROJECTS);
    for entry in &mut unreadable {
        if let Some((cut, _)) = entry.char_indices().nth(MAX_UNREADABLE_CHARS) {
            entry.truncate(cut);
            entry.push_str("...");
        }
    }
    let elided_by_cap = skipped.len();
    skipped.truncate(MAX_NAMED_PROJECTS);
    let names: Vec<String> = projects.iter().map(|p| p.name.clone()).collect();

    let mut result = SearchAllResult {
        registry_available: true,
        queried,
        unreadable,
        unreadable_omitted,
        elided_by_cap,
        skipped_projects: skipped,
        ..base
    };
    // Budgeted against the envelope: an eighth for the extra nesting level, then
    // the other fields, then the names of whatever gets trimmed.
    let overhead = serde_json::to_string_pretty(&result).map_or(0, |s| s.len());
    let trimmed_names = serde_json::to_string_pretty(&names[..names.len().min(MAX_NAMED_PROJECTS)])
        .map_or(0, |s| s.len());
    let budget = mcp_list_budget()
        .saturating_sub(mcp_list_budget() / 8)
        .saturating_sub(overhead + trimmed_names);
    let (kept, omitted) = fit_to_budget(projects, budget);
    result.omitted_by_budget = omitted;
    result.omitted_projects = names
        .into_iter()
        .skip(kept.len())
        .take(MAX_NAMED_PROJECTS)
        .collect();
    result.projects = kept;
    result
}

/// Choose which projects a fan-out queries, and name what the cap left out.
///
/// Mirrors `select_candidates` in `crates/cartog/src/commands/search_all.rs`. The
/// logic is duplicated rather than shared because no existing crate can host
/// it: `cartog-registry` deliberately carries no `cartog-db` dependency (so a
/// graph-schema bump never forces a registry migration) and `cartog-db`
/// depends only on `cartog-core`. Keep the two in step.
///
/// Excludes the caller's own project — `cartog_search` covers that, and
/// including it would double-report every hit. Orders most-symbols-first so
/// a cap keeps substantial projects rather than registry order. No cap means
/// every eligible project.
pub(crate) fn select_fanout_candidates(
    rows: Vec<cartog_registry::ProjectRow>,
    current_db: &Path,
    under: Option<&str>,
    lang: Option<&str>,
    max_projects: Option<usize>,
) -> (Vec<cartog_registry::ProjectRow>, Vec<String>) {
    let current = (!current_db.as_os_str().is_empty())
        .then(|| cartog_registry::slot_for_db("serve", current_db));
    let under = under.map(|u| canonical_path(Path::new(u)));

    let mut kept: Vec<cartog_registry::ProjectRow> = rows
        .into_iter()
        .filter(|r| {
            let slot = cartog_registry::slot_for_db("serve", &r.db_path);
            current.as_deref() != Some(slot.as_str()) && current.as_deref() != Some(r.id.as_str())
        })
        .filter(|r| !r.markers.missing)
        .filter(|r| match &under {
            Some(u) => canonical_path(&r.root).starts_with(u),
            None => true,
        })
        .filter(|r| match lang {
            Some(l) => r
                .languages
                .iter()
                .any(|(name, _)| name.eq_ignore_ascii_case(l)),
            None => true,
        })
        .collect();

    kept.sort_by(|a, b| {
        b.symbol_count
            .unwrap_or(0)
            .cmp(&a.symbol_count.unwrap_or(0))
            .then_with(|| a.display_name().cmp(b.display_name()))
    });

    let cap = max_projects.map_or(kept.len(), |c| c.max(1).min(kept.len()));
    let skipped = kept
        .split_off(cap)
        .iter()
        .map(|r| r.display_name().to_string())
        .collect();
    (kept, skipped)
}

/// Query one foreign project, read-only.
///
/// `open_readonly` also refuses a schema this binary does not own, which is the
/// right outcome: a drifted graph's rows cannot be trusted, so the project is
/// reported unreadable rather than half-answered.
fn query_project(
    row: &cartog_registry::ProjectRow,
    query: &str,
    kind: Option<cartog_core::SymbolKind>,
    limit: u32,
    federation: Federation,
) -> anyhow::Result<Vec<cartog_core::Symbol>> {
    let db = cartog_db::Database::open_readonly(&row.db_path)?;
    let mut symbols = db.search(query, kind, None, limit)?;
    if mcp_compact() || !federation.reads_code() {
        symbols.compact_in_place();
    }
    // Docstrings and signatures are source text, which names-only access does not give.
    if !federation.reads_code() {
        for symbol in &mut symbols {
            symbol.signature = None;
        }
    }
    Ok(symbols)
}

/// `canonicalize` when the path exists, else the path as given, so a filter
/// still behaves sensibly for a project whose database has been removed.
///
/// A bare `~` and `~<sep>path` both expand to the current user's home
/// directory; `~user` is preserved as written, since another account's home is
/// not something to guess at. `config::expand_tilde` on the CLI side states the
/// same contract, and `a_bare_tilde_expands_and_a_user_tilde_does_not` pins the
/// pair — they drifted once already, when only one of them expanded a bare `~`.
///
/// `pub(crate)` so that test can assert the contract directly.
pub(crate) fn canonical_path(p: &Path) -> std::path::PathBuf {
    // Expand before canonicalizing: an agent may pass `~/work` literally, and
    // `canonicalize` leaves a tilde alone — so `starts_with` would match
    // nothing and the fan-out would silently return zero projects.
    let expanded = match p.strip_prefix("~") {
        Ok(rest) => match std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
            Some(home) => std::path::PathBuf::from(home).join(rest),
            None => p.to_path_buf(),
        },
        Err(_) => p.to_path_buf(),
    };
    expanded.canonicalize().unwrap_or(expanded)
}

/// `pub(crate)` for `tests/search_all.rs`, which drives this pure renderer
/// directly; no production caller outside this module.
pub(crate) fn render_search_all(
    result: &SearchAllResult,
    query: &str,
    federation: Federation,
) -> String {
    if result.semantic {
        return render_semantic(result, query);
    }
    // Builds the header, then *falls through* to the unreadable/elided
    // sections rather than returning. Returning early here reported "no
    // symbols matched" when in truth no database had been read successfully —
    // a false negative that reads as "the symbol is not there".
    let mut out = if result.projects.is_empty() && result.omitted_by_budget > 0 {
        format!("Matches for '{query}' were found, but none fits the response budget.\n")
    } else if result.projects.is_empty() {
        let searched = result
            .queried
            .saturating_sub(result.unreadable.len() + result.unreadable_omitted);
        if result.queried == 0 {
            // Nothing was selected, so nothing was searched. Saying "no symbols
            // matching" implies otherwise, and an agent reads that as "the
            // symbol exists nowhere else" and stops looking.
            //
            // Deliberately does not blame the filter: `under`/`lang` are only
            // two of the reasons a row is dropped. Self-exclusion (this is the
            // only registered project) and a `missing` marker both run first,
            // and the earlier wording sent a reader to widen a filter they had
            // never set. The cap cannot land here at all — its minimum is 1, so an
            // elision always leaves a candidate queried
            // (`the_cap_cannot_elide_every_candidate` in the MCP tests).
            format!("Nothing was searched for '{query}'.\n")
        } else if searched == 0 {
            format!(
                "No project could be searched for '{query}' — none of the {} candidate(s) \
                 could be read.\n",
                result.queried,
            )
        } else {
            format!("No symbols matching '{query}' in {searched} other project(s).\n")
        }
    } else {
        let total: usize = result.projects.iter().map(|p| p.symbols.len()).sum();
        format!(
            "{total} match(es) for '{query}' across {} of {} project(s). Ranked within each \
             project; cross-project relevance is not comparable.\n",
            result.projects.len(),
            result.queried,
        )
    };
    for p in &result.projects {
        push_project_heading(&mut out, p);
        for s in &p.symbols {
            out.push_str(&format!(
                "  {} — {}:{}\n",
                printable(&s.name),
                printable(&s.file_path),
                s.start_line
            ));
        }
        if federation.reads_code() {
            out.push_str(&format!("  project: {}\n", printable(&p.db_path)));
        } else {
            out.push_str(&format!("  --db {}\n", printable(&p.db_path)));
        }
    }
    push_search_all_tail(&mut out, result, federation);
    out
}

/// What to do after a cross-project search, including why nothing was searched.
pub(crate) fn search_all_hint(
    result: &SearchAllResult,
    federation: Federation,
) -> Option<&'static str> {
    if !result.projects.is_empty() {
        return Some(if federation.reads_code() {
            "Next: pass a project's `db_path` as `project` to cartog_refs (instead of grep) to find \
             who calls or uses a symbol there, or to cartog_context to see how it works."
        } else {
            "Next: run `cartog refs <symbol> --db <db_path>` in a shell to find who calls or uses \
             a symbol in that project."
        });
    }
    if result.queried == 0 {
        return Some(
            "No other indexed project was eligible to search. Check `cartog_list_projects`: \
             another project must be indexed, not this one, not missing, and within any \
             `under`/`lang` given.",
        );
    }
    if result.queried == result.unreadable.len() + result.unreadable_omitted {
        return Some(
            "No project could be read, so this does not mean there is no match: see `unreadable`.",
        );
    }
    let no_name_matched = !result.semantic && result.omitted_by_budget == 0;
    (no_name_matched && federation.reads_code()).then_some(
        "Only symbol names were searched. For a question or a topic, retry with `semantic: true`.",
    )
}

pub(crate) fn printable_all(names: &[String]) -> Vec<String> {
    names.iter().map(|n| printable(n).into_owned()).collect()
}

/// Name, root and description of one matched project: all repository-authored.
pub(crate) fn push_project_heading(out: &mut String, p: &ProjectMatches) {
    out.push_str(&format!(
        "\n{} ({})\n",
        printable(&p.name),
        printable(&p.root)
    ));
    if let Some(d) = &p.description {
        let source = p.description_source.as_deref().unwrap_or("unknown");
        out.push_str(&format!("  repo says ({source}): {}\n", printable(d)));
    }
}

/// What was not searched or not shown, then the next step, appended to either rendering.
pub(crate) fn push_search_all_tail(
    out: &mut String,
    result: &SearchAllResult,
    federation: Federation,
) {
    if !result.unreadable.is_empty() {
        let total = result.unreadable.len() + result.unreadable_omitted;
        out.push_str(&format!(
            "\nCould not read {total} project(s):\n  {}\n",
            result
                .unreadable
                .iter()
                .map(|entry| printable(entry))
                .collect::<Vec<_>>()
                .join("\n  "),
        ));
        if result.unreadable_omitted > 0 {
            out.push_str(&format!("  and {} more\n", result.unreadable_omitted));
        }
    }
    if result.elided_by_cap > 0 {
        out.push_str(&format!(
            "\n{} more eligible project(s) were NOT searched (max_projects cap): {}. Raise or \
             omit max_projects to search them.\n",
            result.elided_by_cap,
            cartog_registry::name_some(
                &printable_all(&result.skipped_projects),
                result.elided_by_cap,
                MAX_NAMED_PROJECTS
            ),
        ));
    }
    if result.omitted_by_budget > 0 {
        out.push_str(&format!(
            "\n{} more project(s) with matches omitted to fit the response budget: {}. Narrow \
             with `under`, `lang` or a lower `limit`.\n",
            result.omitted_by_budget,
            cartog_registry::name_some(
                &printable_all(&result.omitted_projects),
                result.omitted_by_budget,
                MAX_NAMED_PROJECTS
            ),
        ));
    }
    if let Some(hint) = search_all_hint(result, federation) {
        out.push_str(&format!("\n{hint}\n"));
    }
}
