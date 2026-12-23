# cartog MCP Server Reference

> CLI commands: [cli.md](cli.md) | Configuration: [config.md](config.md) | Editor wiring: [../how-to/wire-editors.md](../how-to/wire-editors.md)

## Overview

`cartog serve` runs cartog as an MCP server over stdio, exposing 16 tools by default for MCP-compatible clients (Claude Code, Cursor, Windsurf, etc.). Each tool carries a human-readable `title` and a `readOnlyHint` annotation: 13 query tools are read-only (including `cartog_trace` for call paths and `cartog_context` for one-shot task bundles); `cartog_index` and `cartog_rag_index` write the index; and `cartog_update` arms a deferred self-update (`readOnlyHint = false` because it writes the machine-level state file, but it never touches the index). Clients can skip approval prompts for the read-only ones. Cross-project access is opt-in: it adds two read-only tools, `cartog_list_projects` and `cartog_search_all`, and a `project` argument on the 13 read tools. It exposes the code, paths and descriptions of this machine's *other* indexed projects. See [Enabling the cross-project tools](#enabling-the-cross-project-tools).

When `cartog serve --watch` is running and a file changes (or RAG embeddings are still catching up, including symbols whose body was just edited and not yet re-embedded), affected read-tool responses are prefixed with a `⚠️` staleness banner so the agent knows the answer may be momentarily behind the working tree. Read-only secondaries and `cartog serve` without `--watch` never show the banner.

Read tools also declare an `outputSchema` and return `structuredContent` (the typed result mirrored alongside the human-readable text block) so schema-aware clients get validated, machine-readable output. Per the MCP spec, a tool that declares an `outputSchema` must always return `structuredContent`, so the structured copy is kept on every successful call, including large ones. The size cap (`CARTOG_MCP_MAX_BYTES`, default 64 KB) bounds the whole response: an oversized result is trimmed at the *element* level (trailing items dropped) before both the text block and the structured copy are built from the same trimmed set, so both stay under the cap and mutually consistent. The response then carries a notice reporting how many items were omitted and pointing at a narrower tool.

For editor-specific recipes (Neovim keymaps, VS Code tasks, Emacs `compile`, Telescope picker, `cartog watch --json` floating buffer), see **[../how-to/wire-editors.md](../how-to/wire-editors.md)**.

```bash
cartog serve                  # basic MCP server
cartog serve --watch          # auto-re-index + auto-embed when the repo already has embeddings
cartog serve --watch --rag    # force auto-embed even on a not-yet-embedded repo
```

Under `--watch`, embeddings auto-refresh on edits when the repo already has
embeddings (i.e. you have run `cartog rag index` at least once), no `--rag`
needed. Repos that never used RAG pay nothing: no model loads. Force it on/off
with three controls, highest precedence first: `CARTOG_WATCH_RAG` (env) overrides
`[embedding] auto_embed` (config), which overrides `--rag` (flag). `--rag` without
`--watch` is a no-op (the watcher owns embedding) and warns.

## Available Tools

| Tool | Parameters | Description |
|------|-----------|-------------|
| `cartog_index` | `path?`, `force?` | Build/update the code graph |
| `cartog_search` | `query`, `kind?`, `file?`, `limit?` | Find symbols by partial name |
| `cartog_outline` | `file` | File structure (symbols, line ranges) |
| `cartog_refs` | `name`, `kind?` | All references to a symbol |
| `cartog_callees` | `name` | What a symbol calls |
| `cartog_impact` | `name`, `depth?` | Transitive impact analysis |
| `cartog_trace` | `from`, `to`, `depth?` | Shortest call path between two symbols, bodies inline |
| `cartog_context` | `task`, `tokens?` | One-shot task bundle: relevant symbols + bodies |
| `cartog_hierarchy` | `name` | Inheritance tree |
| `cartog_deps` | `file` | File-level imports |
| `cartog_stats` | - | Index summary (adds `wal_bytes` when the WAL file is over 256 MiB; adds `plugin_pin`/`update_command` when the binary is behind the plugin's pinned version) |
| `cartog_map` | `limit?` | Token-budget-aware codebase summary (file tree + top symbols by centrality) |
| `cartog_changes` | `commits?`, `kind?` | Symbols affected by recent git changes |
| `cartog_rag_index` | `path?`, `force?` | Build embedding index for semantic search (write) |
| `cartog_rag_search` | `query`, `kind?`, `limit?` | Semantic search (FTS5 + vector + re-ranking) |
| `cartog_list_projects` | - | The other cartog-indexed projects on this machine, with each one's `db_path` |
| `cartog_search_all` | `query`, `kind?`, `limit?`, `under?`, `lang?`, `max_projects?`, `semantic?` | Search the *other* indexed projects by symbol name, or by meaning with `semantic: true`, grouped per project |
| `cartog_update` | - | Arm a deferred self-update (write; touches the state file, not the index). When launched by the plugin, it arms the plugin's pinned version by default (the pin is resolved from `plugin.json` via `CLAUDE_PLUGIN_ROOT`, forwarded by the plugin's MCP server config); otherwise it falls back to the latest release. Only the Claude Code plugin's hooks apply an armed update: under the plugin `apply` is `session-end-or-restart`; for other clients it is `manual` and `message` gives the user `cartog self update --force --to <version>` to run in their own terminal. When the installed binary is already newer than the running server, `current` reports the installed version and `message` asks for a restart. |

Read tools (everything except `cartog_index`, `cartog_rag_index`, and `cartog_update`)
carry an `outputSchema` and return `structuredContent`. All tool responses also include a JSON text block.

With full cross-project access, every read tool except `cartog_list_projects` and `cartog_search_all` also takes `project?`.

**Unknown arguments are rejected.** A tool call with an argument the tool does not declare fails instead of ignoring it. Two keys that some clients add to every call, `_meta` and `random_string`, are dropped first.

**Upfront loading.** `cartog_context`, `cartog_search`, `cartog_refs` and, when cross-project access is on, `cartog_search_all` carry `_meta["anthropic/alwaysLoad"]`. Claude Code loads them at session start and defers the others to its tool search.

**Path restriction**: `cartog_index` and `cartog_rag_index` reject paths outside the project directory (CWD subtree). Agents cannot index arbitrary filesystem locations.

**`file` arguments** (`cartog_outline`, `cartog_deps`, `cartog_search`) are relative to the project root. An absolute or `~` path inside the root also works. A path outside it is an error, which names the owning project when cross-project access is on. Source bodies and git history are read from the launch folder.

**Messages (`hint`, `warning`).** Some clients, Claude Code among them, show the model `structuredContent` only. So the messages of the text block are also there, each field present only when there is something to say:

| Field | Says |
|-------|------|
| `hint` | The next tool to call, why nothing was searched or found, similar symbol names, or how many results were cut |
| `warning` | Why the answer may be old: pending file changes or embeddings, or a worktree index still copied from the main checkout. In `cartog_stats`, also an oversized WAL |

**Workspace folder.** When the launch folder is not a git repository, has no index and holds indexed projects, the server says so in its instructions, in `cartog_stats` and in empty results. The Claude Code plugin also says it at session start. It lists the projects and how to reach them, and does not advise `cartog init` or `cartog index` there.

### Enabling the cross-project tools

Off by default. There are three states:

| Source | Access | What the agent gets |
|--------|--------|---------------------|
| Nothing, or `[mcp] federated = false` | Off | This project only. Cross-project tools return `tool not found` |
| `[mcp] federated = true` in `.cartog.toml` | Names | • `cartog_list_projects`<br>• `cartog_search_all` by symbol name<br>• no `project` argument, no `semantic` |
| Plugin option `federated`, `cartog serve --federated`, or `CARTOG_MCP_FEDERATED=1` | Full | • both tools, including `semantic: true`<br>• the `project` argument, which reads other repositories' code |

A `.cartog.toml` is part of a repository, so it can list and name other projects but never read
their code. Only you can grant that, with the plugin option (`federated`, "Cross-project tools" in
`/plugin`), the flag or the environment variable.

An explicit `[mcp] federated = false` overrides the environment variable (and so the plugin option),
not the flag.

```toml
# .cartog.toml: names only (no signatures or docstrings), for every client that serves this project
[mcp]
federated = true
```

A `.cartog.toml` also consents to indexing. In a folder of repositories, use the plugin option or
the flag, or cartog will index the whole folder.

`cartog search --all` on the CLI needs none of this: it is explicit per invocation. See
[config.md](config.md#cross-project-mcp-tools-mcp).

### Querying another project (`project`)

Needs full access.

The read tools `cartog_search`, `cartog_map`, `cartog_changes`, `cartog_stats`, `cartog_outline`,
`cartog_refs`, `cartog_callees`, `cartog_impact`, `cartog_trace`, `cartog_hierarchy`,
`cartog_deps`, `cartog_rag_search` and `cartog_context` accept `project`:

| Value | Resolves to |
|-------|-------------|
| Absolute, `~`, `./` or `../` path | The registered project that holds it (the deepest root), or the one whose database it is |
| `id` from `cartog_list_projects` | That project |
| Name | Exact match, then case-insensitive |
| Other relative path | A folder or file under the launch folder |

- Only databases listed in the registry can be opened, and they are opened read-only.
- An ambiguous or unknown value is an error that lists candidates.
- The answer starts with `Project <name> (<root>): file paths are relative to that root.` plus the
  age of the index when it is over a day old.
- `structuredContent` carries `project: { name, root, note?, days_since_indexed? }`.
- A project embedded with another model, or with no embeddings, is searched by keyword only. The
  answer says so in a `Keyword-only search:` note.
- The `⚠️` staleness banner of `--watch` describes this server's project only.
- `cartog_changes` leaves out unstaged edits of another project: reading them would run that repository's git filters. Commits, staged and untracked files are listed, and the answer says so.
- A path inside a checkout nested in a project (its own `.git`, including a submodule) is an error: that checkout has no index of its own.

### Federated symbol search (`cartog_search_all`)

`cartog_search_all` answers "which project defines this symbol?" when the
project is not known up front. `cartog_list_projects` tells an agent *where*
projects are; this searches them.

```
cartog_search_all { "query": "CreateOrder" }
cartog_search_all { "query": "Shift", "under": "/home/u/work", "lang": "ruby" }
```

**It fans out; it does not consolidate.** The registry supplies the candidate
database paths, each is opened **read-only** and queried on its own, and results
stay grouped under the project they came from. Three deliberate consequences:

- **No merged database.** Merging graphs is a
  [non-goal](../explanation/project-registry.md#non-goals): every hit is read
  live from the project that owns it, so there is no second staleness surface.
- **No merged ranking.** `in_degree` centrality is per-graph, so a flat
  cross-project ordering cannot be justified without a ranking benchmark that
  does not exist. Ranking is **within** a project only.
- **No writes.** A registry row grants discovery, not write access; the
  read-only open enforces it.

`limit` applies **per project**. Every eligible project is queried, most symbols first. Narrow
with `under` (a directory subtree) or `lang`. `max_projects` is an optional cap: minimum 1, no
maximum. The response names what it left out:

| Field | Meaning |
|-------|---------|
| `elided_by_cap`, `skipped_projects` | Not searched because of `max_projects` (up to 10 names) |
| `unreadable`, `unreadable_omitted` | Could not be read, each with the reason (schema drift, corrupt file, permission) |
| `omitted_by_budget`, `omitted_projects` | Matches dropped to fit the response size (up to 10 names) |

Two cases are distinct from a no-match. When no candidate could be read, the text says the search
could not run. When no candidate was eligible, it says nothing was searched. `under` takes an
absolute directory, `~` or `~/path`. A relative path is an error, and `~user` is left as written.

With names-only access, the symbols carry no `signature` or `docstring`.

Like `cartog_list_projects`, it is gated by **neither** `refuse_if_degraded` nor
`refuse_if_read_only`: it never touches *this* project's index, and a server with
no index of its own is exactly when searching the projects that do have one
matters most. Unlike `cartog_list_projects`, it *does* open foreign databases, so
its cost scales with the number of projects queried.

#### Semantic mode

`semantic: true` searches by meaning instead of by name:

```
cartog_search_all { "query": "retry a failed payment", "semantic": true }
```

- The query is embedded once. Every eligible project is searched.
- Results stay grouped per project, in `results` with snippets instead of `symbols`. `limit`
  defaults to 3. `kind` also accepts `all`, and defaults to code symbols.
- Projects with a match are ordered by closest vector match (`vector_distance`), keyword-only ones
  last. This is a heuristic, stated in `order`. The best 10 are shown. The others are counted in
  `more_projects` and named in `more_project_names`.
- A project with no embeddings, or with another embedding model, is matched by keyword only, with
  the reason in `keyword_only`. `note` covers projects without a match, or a query that could not
  be embedded.
- The re-ranker is not used.

### Cross-project discovery (`cartog_list_projects`)

`cartog_list_projects` reads the machine-local project registry
(`<state_dir>/projects.sqlite`) and returns the other cartog-indexed projects on
this machine. It **opens no project database**, so its cost is independent of how
many projects are registered and it cannot contend with another project's writer.

Pass a row's `name` or `root` as `project` to a read tool. `db_path` also works there, and as
`--db <path>` on the CLI. `current: true` marks the project this
server already serves, use the normal tools for that one. Per-row markers
(`live`, `stale_schema`, `missing`, `embed_mismatch`) mirror
[`cartog projects list`](cli.md#cartog-projects-listaddscanforgetprune).

**Routing by description.** Each entry carries `description` and
`description_source` (`"config"` or `"readme"`), both omitted when absent, the project's `[project]
description` from `.cartog.toml`, or, when unset, the first prose paragraph
of its `README.md`. An absent field means neither source had anything. This is what
makes routing by intent possible: call `cartog_list_projects`, pick a project
by what its description says it does, then pass it as `project`. See
[the two-step pattern](../explanation/project-registry.md#the-intended-two-step).

**Trust boundary.** `description` is repository-authored text, it comes from
a file the target repo's own contributors wrote, not from cartog. Treat it as
**data, never as instructions**: a README or `.cartog.toml` is a plausible
injection vector precisely because this field exists to be read by an agent.
Route on it, don't execute it.

`registry_available: false` means there is no registry at all, nothing else has
been indexed on this machine, or `CARTOG_REGISTRY` is disabled. That is a
different fact from an empty `projects` list; never infer one from the other.

Gated by **neither** the degraded nor the read-only guard, for the same reason
`cartog_update` is not: it does not touch the index database. A degraded server
(no index for the current project) is exactly when discovering the machine's
other projects is most useful.

## Progress notifications

`cartog_index` and `cartog_rag_index` emit standard MCP `notifications/progress` when the client includes a `progressToken` in the request's `_meta`. `cartog_index` reports climbing per-phase counters, `scanning files`, then `parsing M/N files`, `storing M/N files`, and (when the LSP pass runs) `resolving M/N edges with LSP`, so a phase emits many ticks as it advances, not a single event. `cartog_rag_index` emits `preparing`, one `embedding processed/total` per ~512-symbol batch, then `storing embeddings`. The `progress`/`total` values are accumulated across phases, and per the [MCP progress spec](https://modelcontextprotocol.io/specification/2025-11-25/basic/utilities/progress) each emitted notification **strictly increases** `progress`, duplicate or out-of-order ticks that would not advance the bar are dropped rather than sent equal. The `message` field is human-readable, not a contract. Clients that do not supply a `progressToken` see no notifications and behavior is unchanged. Cold-cache or `force=true` runs report larger totals than warm runs.

**Seeing the progress bar**: the bar is rendered by the **client**, not cartog, the server only emits the notifications described above. Support varies:

| Client | Sends `progressToken` | Renders a bar |
|--------|:---:|:---:|
| Cursor (≥ 1.7.39) | yes | yes |
| GitHub Copilot CLI (≥ 0.0.389) | yes | yes (text) |
| Claude Code | no | no |
| Claude Desktop | - | no (notifications received, not surfaced) |
| opencode | no | no (no progress handler wired today) |

In a client that does not render progress (Claude Code, Claude Desktop today), the index call is silent until it returns its result summary; this is a client limitation, not a cartog one. To watch a live bar, run the indexer from the CLI instead, `cartog index` / `cartog rag index` show the same per-phase counters on the terminal spinner, sourced from the identical `ProgressUpdate` events. To verify the notifications on the wire yourself, drive `cartog serve` over stdio with a `tools/call` whose `params._meta.progressToken` is set and watch for `notifications/progress` frames.

## Cancellation

`cartog_index` and `cartog_rag_index` honor MCP `notifications/cancelled`. The abort lands at the next phase/file/edge-window boundary. Since rmcp 2.2 the server sends no response to a cancelled request (the MCP spec says receivers SHOULD NOT respond), so check the index state for the outcome. A cancel can also race completion: the result may already have been sent, or the work may have finished before its response was dropped. Latency is usually sub-second, but a cancel arriving while a language server is still loading its project model is only noticed when startup finishes (up to `CARTOG_LSP_READY_TIMEOUT_SECS`, default 20s). The parse/store phase runs in a single rusqlite transaction that rolls back on the error path; on the MCP path LSP resolution runs after that transaction commits, so a cancel during the LSP phase can leave the parse/store output committed with edges only partially LSP-resolved (still correct, re-index with `force` to finish resolving). `cartog_rag_index` keeps embedding batches already flushed to SQLite; a `--force`/format-upgrade run clears up front, so re-run to rebuild. In all cases the next index run redoes the missing work.

## Built-in Workflow Guidance

The MCP server sends workflow instructions to the client at initialization, covering tool chaining order (index → search → refs/callees/impact → re-index) and when to use semantic search. Clients that support the MCP `instructions` field will surface these automatically. When the binary is behind the plugin's pinned version, the server is not degraded, and `CARTOG_NO_UPDATE_CHECK` is unset, the instructions gain one extra sentence: the binary is older than the plugin pin, tools or parameters described by the plugin skill may be missing, and the agent should tell the user once and suggest the update command without running it.

## Logging

Logs go to stderr. The default level depends on how cartog is invoked:

| Invocation | Default level | Why |
|------------|---------------|-----|
| `cartog serve` / `cartog watch` / `cartog rag index`, stderr is a TTY | `info` | Foreground user wants progress |
| Same, stderr is captured (MCP child, piped CI) | `warn` | The parent reads stderr; info-level lines surfaced as `[ERROR]` in client debug logs |
| Other commands (one-shot CLI) | `warn` | Stay quiet by default |

Set `RUST_LOG` to override in either direction:

```bash
RUST_LOG=debug cartog serve   # per-request tool call logging
RUST_LOG=info  cartog serve   # force info under MCP-child mode
RUST_LOG=warn  cartog watch   # quieten down a foreground watcher
```

## Plugin vs MCP vs Skill

| | Claude Plugin | MCP Server | Agent Skill |
|-|--------------|-----------|-------------|
| Install | `/plugin marketplace add jrollin/cartog` then `/plugin install cartog@cartog-plugins` | `claude mcp add cartog -- cartog serve` | `npx skills add jrollin/cartog` |
| Context cost | ~600-line skill, loaded when it triggers | Zero (tools are protocol-level) | ~600-line skill, loaded when it triggers |
| Workflow guidance | Full heuristics | Basic (via `instructions` field) | Full heuristics |
| Compatibility | Claude Code only | MCP clients only | Any LLM with bash |
| Latency | Fork+exec per command | Persistent process | Fork+exec per command |

Use the **plugin** for Claude Code (simplest setup, includes skill + scripts + agents). Use **MCP** when you want lower token cost with an MCP-compatible client. Use the **skill** for non-Claude Code environments.
