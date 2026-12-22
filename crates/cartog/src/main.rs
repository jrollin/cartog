mod cli;
mod commands;
mod config;
use cartog::auto_check::{self, CommandKind, MaybeSpawnInput};
use cartog::registry_hook;
use cartog::state;

use anyhow::Result;
use cartog_mcp as mcp;
use clap::Parser;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use cli::{Cli, Command, ProjectsCommand, RagCommand, SelfCommand};

/// How long `serve` waits for in-flight blocking tasks after `run_server` returns.
/// Dropping a runtime waits on them unboundedly, so a wedged index pass would block exit.
/// Accepted trade-off: a task abandoned after the grace skips its destructors, so a wedged LSP child may outlive `serve`.
const SERVE_SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(3);

/// Public-default GitHub latest-release endpoint for the daily background
/// check. Override via `CARTOG_GITHUB_API_URL` (used by integration tests).
const DEFAULT_GITHUB_LATEST_URL: &str =
    "https://api.github.com/repos/jrollin/cartog/releases/latest";

/// If `cmd` is a subcommand that depends on a successfully-parsed
/// `[remote]` (and therefore must not run against a rejected config),
/// return its short verb for the user-facing error message. Returns
/// `None` for every other command. Centralising this here keeps the
/// "list of remote commands" in one place — adding a future
/// `cartog mirror` only requires extending this match.
fn remote_command_label(cmd: &Command) -> Option<&'static str> {
    match cmd {
        Command::Push { .. } => Some("push"),
        Command::Pull { .. } => Some("pull"),
        _ => None,
    }
}

/// Commands that build a code-graph index and therefore consume the
/// `[index]`/`[security]`/`[lsp]` config — used to warn when a rejected config
/// silently drops those settings.
fn indexes_with_config(cmd: &Command) -> bool {
    matches!(
        cmd,
        Command::Index { .. }
            | Command::Watch { .. }
            | Command::Serve { .. }
            | Command::Rag(RagCommand::Index { .. })
    )
}

/// Commands that read or write the current project's index.
fn opens_project_db(cmd: &Command) -> bool {
    !matches!(
        cmd,
        Command::Config
            | Command::Init { .. }
            | Command::Ide { .. }
            | Command::Install { .. }
            | Command::Uninstall { .. }
            | Command::Rag(RagCommand::Setup)
            | Command::Projects(_)
            | Command::Self_(_)
            | Command::Completions { .. }
            | Command::Manpage
    )
}

/// A cloned repository must not read or overwrite another project's index.
fn refuse_foreign_db(db_path: &Path, root: Option<&Path>) -> Result<()> {
    // SQLite opens a `file:` URI wherever it points, which the owner check cannot follow.
    if db_path.to_string_lossy().starts_with("file:") {
        anyhow::bail!(
            "`[database] path` in .cartog.toml is a `file:` URI ({}). Use a plain file path, \
             or pass --db <PATH>.",
            db_path.display()
        );
    }
    if let Some(owner) = root.and_then(|root| config::foreign_db_owner(db_path, root)) {
        anyhow::bail!(
            "this repository points cartog at {}, the index of another project ({}). \
             Refusing to use it: check `[database] path` in .cartog.toml and any `.cartog` \
             symlink. If this is intended, pass --db <PATH> or set CARTOG_DB.",
            db_path.display(),
            owner.display()
        );
    }
    Ok(())
}

/// Explicit one-shot index creators gated by the consent rule: with no config
/// and no existing index, these refuse rather than materialize a `.cartog/`.
/// Defined as the `indexes_with_config` set minus `Serve` (which starts
/// degraded instead of refusing) — so a future index command added there is
/// gated automatically, not silently bypassed.
fn is_gated_write_command(cmd: &Command) -> bool {
    indexes_with_config(cmd) && !matches!(cmd, Command::Serve { .. })
}

/// `path` against the cwd, so the owner check and every open see the same file.
/// SQLite's `:memory:` and `file:` names are not file paths.
fn absolute_db_path(path: PathBuf) -> PathBuf {
    let name = path.to_string_lossy();
    if name == ":memory:" || name.starts_with("file:") {
        return path;
    }
    std::path::absolute(&path).unwrap_or(path)
}

/// The directory a command is about to index, when it may seed a new database.
fn seed_index_root(cmd: &Command) -> Option<&Path> {
    match cmd {
        Command::Index {
            path, force: false, ..
        }
        | Command::Rag(RagCommand::Index {
            path, force: false, ..
        })
        | Command::Watch { path, .. } => Some(Path::new(path)),
        // Without `--watch` nothing indexes next: the copy would answer as this worktree.
        Command::Serve { watch: true, .. } => Some(Path::new(".")),
        _ => None,
    }
}

/// Long-lived commands (`serve`, `watch`) skip the auto-check — they run
/// for hours and the user never sees a hint printed at the *start* anyway.
fn classify_command(cmd: &Command) -> CommandKind {
    match cmd {
        Command::Serve { .. } | Command::Watch { .. } => CommandKind::LongLived,
        _ => CommandKind::Quick,
    }
}

/// Walk up from cwd to the git root (`cartog_core::is_git_root`); fall back to cwd. Used by `doctor` and `self migrate-db`.
fn project_root_from_cwd() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut dir = cwd.clone();
    loop {
        if cartog_core::is_git_root(&dir) {
            return dir;
        }
        if !dir.pop() {
            break;
        }
    }
    cwd
}

fn run_auto_check_epilogue(command_kind: CommandKind) {
    let api_url = std::env::var("CARTOG_GITHUB_API_URL")
        .unwrap_or_else(|_| DEFAULT_GITHUB_LATEST_URL.to_string());
    let state_path = state::default_state_file();
    let disabled_env = std::env::var("CARTOG_NO_UPDATE_CHECK").ok();
    let mode_env = std::env::var("CARTOG_UPDATE_CHECK").ok();
    let stdout_is_tty = std::io::stdout().is_terminal();

    auto_check::maybe_spawn(MaybeSpawnInput {
        command_kind,
        stdout_is_tty,
        disabled_env: disabled_env.as_deref(),
        mode_env: mode_env.as_deref(),
        state_path: state_path.as_deref(),
        api_url: &api_url,
        current_version: env!("CARGO_PKG_VERSION"),
        now: SystemTime::now(),
    });
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Resolve database path: --db / CARTOG_DB > .cartog.toml > git root > cwd.
    //
    // `config_load` may be `Rejected` when `.cartog.toml` exists but failed
    // its security pre-check or schema validation. We surface that as a hard
    // error before dispatching push/pull/doctor — silently falling back to
    // defaults would mask the user's security-relevant config error with a
    // downstream "no remote configured" message.
    let config_load = config::load_config();

    // Refuse commands that depend on a successfully-parsed `[remote]`
    // (`push`, `pull`) when the config was rejected. Doctor and config
    // are NOT in this set: they're the commands users run to *diagnose*
    // a broken config, so they need to keep running — they just receive
    // a `config_rejected` signal so they can show an explicit "rejected"
    // status instead of silently reporting defaults.
    if config_load.is_rejected() {
        if let Some(verb) = remote_command_label(&cli.command) {
            anyhow::bail!(
                "refusing to run `cartog {verb}`: configuration file {} was rejected \
                 (see earlier stderr for details). Fix the config before retrying.",
                config_load
                    .path()
                    .expect("Rejected variant always has a path")
                    .display(),
            );
        }
    }

    let config_rejected = config_load.is_rejected();
    // Consent signal #1: a `.cartog.toml` exists. Captured before
    // `config_or_default` collapses the enum to a plain config.
    let consent = config_load.consent();
    let config_path = config_load.path().map(|p| p.to_path_buf());
    // A rejected config silently falls back to defaults, so an indexing command
    // would ignore `[database] path`, `[index] exclude`, `[security]`, and
    // `[lsp.<lang>]` without saying so. The underlying parse error is already on
    // stderr; add a note that those settings were dropped for commands that
    // actually consume them.
    if config_rejected && indexes_with_config(&cli.command) {
        if let Some(p) = &config_path {
            eprintln!(
                "cartog: note: {} was rejected; running with defaults \
                 ([database] path, [index] exclude, [security], [lsp], and \
                 [mcp] federated settings ignored).",
                p.display()
            );
        }
    }
    let cartog_config = config_load.config_or_default();

    let db_path = absolute_db_path(config::resolve_db_path(cli.db.clone(), &cartog_config));
    let configured_db = cartog_config
        .database
        .as_ref()
        .is_some_and(|d| d.path.is_some());
    let project_root =
        config::current_project_root(config_path.as_deref().filter(|_| configured_db));
    if cli.db.is_none() && opens_project_db(&cli.command) {
        refuse_foreign_db(&db_path, project_root.as_deref())?;
    }
    // What `serve` and `pull` record. `--db` says nothing about which project it serves.
    let recorded_root = project_root.filter(|_| cli.db.is_none());
    // Consent gate: may we create a fresh `.cartog/` for this project? True when
    // a `.cartog.toml` exists (parsed or not), the DB already exists, or
    // `CARTOG_AUTO_INIT` is set. The explicit one-shot creators (`index` /
    // `rag index` / `watch`) refuse up front when this is false; `serve` instead
    // starts degraded (threaded in below), and read commands fall back to an
    // empty in-memory DB (see `commands::shared::open_db`).
    // A rejected config may have named a `[database] path` we could not read, so
    // creating a *fresh* index would silently materialize it at the default
    // location the user configured away from. `--db`/`CARTOG_DB` is an explicit
    // override and settles the question; an existing DB means the location is
    // already established.
    //
    // This suppresses `allow_create` rather than only bailing below, so every
    // creator honors it: `serve` builds its own DB from this flag and would
    // otherwise create the default path while the CLI refused it.
    let creation = config::IndexCreation::resolve(
        &db_path,
        consent,
        config_rejected,
        cli.db.as_deref().map(Path::new),
    );
    let db_path_unknown = creation.is_db_path_unknown();
    let allow_create = creation.is_allowed();
    if !allow_create && !db_path_unknown && is_gated_write_command(&cli.command) {
        if let Some(advice) = commands::launch_workspace_advice() {
            anyhow::bail!("refusing to create an index: {advice}.");
        }
        anyhow::bail!(
            "no .cartog.toml in this project and no existing index — refusing to \
             create one. Run `cartog init` to opt in (then `cartog index .`), or set \
             CARTOG_AUTO_INIT=1 to index with defaults without writing a config file."
        );
    }
    if db_path_unknown && is_gated_write_command(&cli.command) {
        anyhow::bail!(
            "{} was rejected, so `[database] path` could not be read — refusing to \
             create a new index at the default location, which may not be where you \
             configured it. Fix the error reported above (see the earlier `cartog:` \
             line), or pass --db <PATH> to choose explicitly.",
            config_path
                .as_deref()
                .unwrap_or(Path::new(".cartog.toml"))
                .display(),
        );
    }
    // What this run may learn about `[project]`. A rejected config collapsed to
    // defaults above, so its empty `[project]` is *unknown*, not absent —
    // sending it as a registry write would erase the stored declared name and
    // description on a single parse error anywhere in the file.
    let project_source = if config_rejected {
        commands::ProjectSource::Rejected
    } else {
        commands::ProjectSource::Config(cartog_config.project.as_ref())
    };
    let provider_config = config::to_provider_config(&cartog_config);
    let redact = config::to_redaction_config(&cartog_config);
    // read_config already validated this, so it only re-builds a known-good
    // filter; the `?` keeps any surprise catchable via main's Result.
    let walk_filter = config::to_walk_filter(&cartog_config).map_err(|e| anyhow::anyhow!("{e}"))?;
    let embedding_dim = provider_config.resolved_dimension();
    let search_tuning = cartog_config
        .rag
        .as_ref()
        .map(|r| r.to_search_tuning())
        .unwrap_or_default();
    let lsp_overrides = config::to_lsp_overrides(&cartog_config);

    // Linked worktree: copy the main checkout's index instead of building from nothing.
    // Resolved even without consent: a degraded `serve` may get it later.
    let worktree_seed = std::env::current_dir().ok().and_then(|cwd| {
        config::resolve_worktree_seed(&cwd, &db_path, cli.db.is_some(), &cartog_config)
    });
    let seeded_from = match (&worktree_seed, seed_index_root(&cli.command)) {
        (Some(seed), Some(root)) if allow_create => seed.apply(&db_path, root),
        _ => None,
    };

    let is_serve = matches!(cli.command, Command::Serve { .. });
    let is_watch = matches!(cli.command, Command::Watch { .. });
    let is_rag = matches!(
        cli.command,
        Command::Rag(RagCommand::Index { .. }) | Command::Rag(RagCommand::Setup)
    );
    // When stderr is captured (MCP child, piped CI output) info-level tracing
    // looks like errors to the parent. Default to warn in that mode so only
    // real problems surface; foreground TTY users keep info-level progress.
    let stderr_is_tty = std::io::stderr().is_terminal();
    let default_level = if (is_serve || is_rag || is_watch) && stderr_is_tty {
        "info"
    } else {
        "warn"
    };

    // Initialize tracing to stderr via `SpinnerSafeWriter`, which clears the
    // spinner line before each record so info logs and a live spinner coexist
    // without garbling each other (no more level-based suppression). Stdout
    // stays clean for CLI output and MCP protocol.
    tracing_subscriber::fmt()
        .with_writer(commands::SpinnerSafeWriter)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new(default_level)),
        )
        .init();

    // Surface resolved paths once tracing is live so `-v` / RUST_LOG=info users
    // can see which config and DB are actually in effect.
    if let Some(ref p) = config_path {
        tracing::info!(path = %p.display(), "loaded .cartog.toml");
    } else {
        tracing::debug!("no .cartog.toml found; using defaults");
    }
    tracing::debug!(path = %db_path.display(), "resolved database path");

    // Token budget only applies to human-readable output
    let token_budget = if cli.json { None } else { cli.tokens };

    // Field-stripping only applies to JSON output (a no-op for human text).
    let compact = cli.json && cli.compact;

    // The Claude Code plugin's channel for the federated opt-in.
    let federated_env = std::env::var("CARTOG_MCP_FEDERATED").ok();

    // Classify before the match consumes cli.command.
    let command_kind = classify_command(&cli.command);

    let result = match cli.command {
        Command::Index {
            path,
            force,
            no_lsp,
            jobs,
            rag,
        } => {
            // --jobs wins over CARTOG_JOBS / [index] jobs (already in walk_filter).
            let filter = match jobs {
                Some(n) => cartog_indexer::WalkFilter {
                    jobs: n,
                    ..walk_filter.clone()
                },
                None => walk_filter.clone(),
            };
            commands::cmd_index(
                &db_path,
                &path,
                force,
                !no_lsp,
                cli.json,
                embedding_dim,
                redact,
                &lsp_overrides,
                &filter,
                project_source,
                seeded_from.as_deref(),
                rag.then_some(&provider_config),
            )
        }
        Command::Outline { file } => commands::cmd_outline(
            &db_path,
            &file,
            cli.json,
            compact,
            token_budget,
            embedding_dim,
        ),
        Command::Callees { name } => {
            commands::cmd_callees(&db_path, &name, cli.json, token_budget, embedding_dim)
        }
        Command::Impact { name, depth } => commands::cmd_impact(
            &db_path,
            &name,
            depth,
            cli.json,
            token_budget,
            embedding_dim,
        ),
        Command::Context { task, tokens } => commands::cmd_context(
            &db_path,
            &task,
            tokens,
            cli.json,
            compact,
            &provider_config,
            &search_tuning,
        ),
        Command::Trace { from, to, depth } => commands::cmd_trace(
            &db_path,
            &from,
            &to,
            depth,
            cli.json,
            compact,
            token_budget,
            embedding_dim,
        ),
        Command::Refs { name, kind } => commands::cmd_refs(
            &db_path,
            &name,
            kind,
            cli.json,
            compact,
            token_budget,
            embedding_dim,
        ),
        Command::Hierarchy { name, mermaid } => commands::cmd_hierarchy(
            &db_path,
            &name,
            cli.json,
            mermaid,
            token_budget,
            embedding_dim,
        ),
        Command::Deps { file, mermaid } => commands::cmd_deps(
            &db_path,
            &file,
            cli.json,
            mermaid,
            token_budget,
            embedding_dim,
        ),
        Command::Stats { savings } => {
            commands::cmd_stats(&db_path, cli.json, token_budget, embedding_dim, savings)
        }
        Command::Savings => {
            commands::cmd_stats(&db_path, cli.json, token_budget, embedding_dim, true)
        }
        Command::Push { remote } => {
            commands::cmd_push(&db_path, &cartog_config, remote.as_deref(), cli.json)
        }
        Command::Pull {
            remote,
            force,
            no_sign_request,
        } => commands::cmd_pull(
            &db_path,
            &cartog_config,
            project_source,
            remote.as_deref(),
            force,
            no_sign_request,
            recorded_root.as_deref(),
            cli.json,
        ),
        Command::Config => commands::cmd_config(
            &cartog_config,
            config_path.as_deref(),
            config_rejected,
            &db_path,
            cli.json,
            federated_env.as_deref(),
        ),
        Command::Doctor => commands::cmd_doctor(
            &cartog_config,
            config_path.as_deref(),
            config_rejected,
            &db_path,
            &project_root_from_cwd(),
            cli.json,
            embedding_dim,
            &provider_config,
        ),
        Command::Search {
            query,
            kind,
            file,
            limit,
            all,
            under,
            lang,
            max_projects,
        } => {
            if all {
                commands::cmd_search_all(
                    &db_path,
                    &query,
                    kind,
                    limit,
                    &commands::FanoutFilter {
                        under: under.map(Into::into),
                        lang,
                        max_projects,
                    },
                    commands::OutputOpts {
                        json: cli.json,
                        compact,
                        token_budget,
                    },
                )
            } else {
                commands::cmd_search(
                    &db_path,
                    &query,
                    kind,
                    file.as_deref(),
                    limit,
                    cli.json,
                    compact,
                    token_budget,
                    embedding_dim,
                )
            }
        }
        Command::Map { tokens, mermaid } => {
            commands::cmd_map(&db_path, tokens, cli.json, compact, mermaid, embedding_dim)
        }
        Command::Changes { commits, kind } => commands::cmd_changes(
            &db_path,
            commits,
            kind,
            cli.json,
            compact,
            token_budget,
            embedding_dim,
        ),
        Command::Watch {
            path,
            debounce,
            rag,
            rag_delay,
        } => commands::cmd_watch(
            &db_path,
            &path,
            debounce,
            config::resolve_auto_embed(rag, &cartog_config),
            rag_delay,
            provider_config,
            redact,
            walk_filter,
            allow_create,
            cli.json,
        ),
        Command::Init { dry_run } => commands::init::cmd_init(dry_run, cli.json),
        Command::Ide {
            client,
            scope,
            yes,
            dry_run,
            no_watch,
            remove,
            rules,
        } => commands::ide::cmd_ide(
            client, scope, yes, dry_run, no_watch, remove, rules, cli.json,
        ),
        Command::Install {
            clients,
            scope,
            dry_run,
            no_watch,
            rules,
        } => commands::ide::cmd_install(clients, scope, dry_run, no_watch, rules, cli.json),
        Command::Uninstall {
            clients,
            scope,
            dry_run,
        } => commands::ide::cmd_uninstall(clients, scope, dry_run, cli.json),
        Command::Serve {
            watch,
            rag,
            federated,
        } => {
            let rag_override = config::resolve_auto_embed(rag, &cartog_config);
            // Auto-embed only runs via the watcher; warn whenever it was requested
            // (flag, [embedding] auto_embed, or CARTOG_WATCH_RAG) without --watch.
            if !watch && rag_override == Some(true) {
                tracing::warn!("auto-embed (--rag / auto_embed / CARTOG_WATCH_RAG) has no effect without --watch");
            }
            let runtime = tokio::runtime::Runtime::new()?;
            // pid_lock_dir/slot must be both-or-neither: a sandboxed host with no
            // resolvable state dir falls back to untracked mode rather than
            // hard-failing on the inverse half-config check in acquire_serve_lock.
            let pid_lock_dir = state::default_state_dir();
            let pid_lock_slot = pid_lock_dir
                .as_ref()
                .map(|_| state::slot_for_db("serve", &db_path));
            let opts = mcp::ServerOptions {
                pid_lock_dir,
                pid_lock_slot,
                // The watcher's live consent re-check keys on `.cartog.toml`
                // existing; tell it when that file is the unreadable one.
                config_unparseable: db_path_unknown,
                // …and let it ask us about a config written *after* startup,
                // which the flag above cannot describe. One definition of
                // "usable" for both, evaluated by the crate that owns the schema.
                config_usable: Some(std::sync::Arc::new(|path: &Path| {
                    config::read_config(path).is_some()
                })),
                federated: config::resolve_federated(
                    federated,
                    federated_env.as_deref(),
                    &cartog_config,
                ),
                plugin_pin: commands::plugin_pin_for_serve(),
                worktree_seed,
                project_root: recorded_root,
            };
            let result = runtime.block_on(mcp::run_server(
                &db_path,
                watch,
                rag_override,
                provider_config,
                redact,
                lsp_overrides,
                walk_filter,
                allow_create,
                opts,
            ));
            runtime.shutdown_timeout(SERVE_SHUTDOWN_GRACE);
            result
        }
        Command::Rag(rag_cmd) => match rag_cmd {
            RagCommand::Setup => commands::cmd_rag_setup(cli.json, &provider_config),
            RagCommand::Index { path, force } => commands::cmd_rag_index(
                &db_path,
                &path,
                force,
                cli.json,
                &provider_config,
                redact,
                &walk_filter,
                project_source,
            ),
            RagCommand::Search {
                query,
                kind,
                limit,
                all: true,
                under,
                lang,
                max_projects,
            } => commands::cmd_rag_search_all(
                &db_path,
                &query,
                kind,
                limit,
                &commands::FanoutFilter {
                    under: under.map(Into::into),
                    lang,
                    max_projects,
                },
                &provider_config,
                &search_tuning,
                commands::OutputOpts {
                    json: cli.json,
                    compact,
                    token_budget,
                },
            ),
            RagCommand::Search {
                query, kind, limit, ..
            } => commands::cmd_rag_search(
                &db_path,
                &query,
                kind,
                limit.unwrap_or(10),
                cli.json,
                compact,
                token_budget,
                &provider_config,
                &search_tuning,
            ),
        },
        // `cartog projects` reads the machine-local registry, never a project
        // index — so it takes no `db_path` and works from any directory,
        // including one that was never indexed. That is the point of a
        // machine-global listing, and it is why `Projects` is absent from
        // `indexes_with_config` (and therefore from the consent gate).
        Command::Projects(sub) => match sub {
            ProjectsCommand::List => commands::cmd_projects_list(cli.json, token_budget),
            ProjectsCommand::Add { path } => commands::cmd_projects_add(&path, cli.json),
            ProjectsCommand::Scan {
                dir,
                depth,
                dry_run,
            } => commands::cmd_projects_scan(&dir, depth, dry_run, cli.json),
            ProjectsCommand::Forget { target } => commands::cmd_projects_forget(&target, cli.json),
            ProjectsCommand::Prune { dry_run } => commands::cmd_projects_prune(dry_run, cli.json),
        },
        Command::Completions { shell } => {
            use clap::CommandFactory;
            let mut cmd = Cli::command();
            clap_complete::generate(shell, &mut cmd, "cartog", &mut std::io::stdout());
            Ok(())
        }
        Command::Manpage => {
            use clap::CommandFactory;
            let cmd = Cli::command();
            clap_mangen::Man::new(cmd)
                .render(&mut std::io::stdout())
                .map_err(Into::into)
        }
        Command::Self_(sub) => match sub {
            SelfCommand::Update {
                check,
                defer,
                to,
                apply_pending,
                at_startup,
                force,
                quiet,
            } => commands::cmd_self_update(
                commands::UpdateMode::from_flags(commands::UpdateFlags {
                    check,
                    defer,
                    to,
                    apply_pending,
                    at_startup,
                    force,
                }),
                &db_path,
                quiet,
                cli.json,
            ),
            SelfCommand::Version => commands::cmd_self_version(cli.json),
            SelfCommand::Rollback => commands::cmd_self_rollback(),
            SelfCommand::MigrateDb { dry_run } => {
                // Explicit --db/CARTOG_DB/[database].path can point outside the project;
                // anchor at the project root in that case, not at the DB parent.
                let explicit_override = cli.db.is_some()
                    || cartog_config
                        .database
                        .as_ref()
                        .is_some_and(|d| d.path.is_some());
                let root = if explicit_override {
                    project_root_from_cwd()
                } else {
                    let parent = db_path
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| ".".into()));
                    if parent.file_name().and_then(|n| n.to_str()) == Some(cartog_db::DB_DIR) {
                        parent.parent().map(Path::to_path_buf).unwrap_or(parent)
                    } else {
                        parent
                    }
                };
                commands::cmd_self_migrate_db(&root, dry_run, cli.json)
            }
        },
    };

    run_auto_check_epilogue(command_kind);

    result
}
