# cartog CLI Reference

> Configuration reference: [config.md](config.md) | MCP tools: [mcp-tools.md](mcp-tools.md)

## Commands

### `cartog index <path>`

Build or update the graph. Run this first, then again after code changes.

```bash
cartog index .              # index current directory
cartog index src/           # index a subdirectory only
cartog index . --force      # full re-index, bypassing change detection
cartog index . --jobs 4     # cap the parse worker pool at 4 threads
cartog index . --rag        # graph pass, then embed what lacks an embedding
```

`--jobs N` caps the worker pool for the CPU-bound parse phase (default / `0` =
auto = CPU count, clamped `1..=64`; use `1` for single-threaded). It overrides
`CARTOG_JOBS` and `[index] jobs` (flag > env > TOML). The cap applies on every
index; for daemons (`serve`/`watch`, which take no flag) set `CARTOG_JOBS` or
`[index] jobs`.

Incremental by default, skips unchanged files (git diff + SHA-256), and within changed files, uses Merkle-tree diffing to update only modified symbols. Stable symbol IDs (`file:kind:qualified_name`) survive line movements, so edges from unchanged files remain valid. The LSP pass skips edges already classified as `resolution_state = 2` (unresolvable: typo, dynamic dispatch, or macro, retried when a matching symbol appears in-tree) or `3` (external: stdlib, dependency, or node_modules, also retried on new in-tree symbols). Use `--force` when results seem stale or after updating cartog itself, it resets state-2 and state-3 markers for a clean retry. See [../explanation/incremental-indexing.md](../explanation/incremental-indexing.md) for full details on change detection layers and edge states.

When a `cartog serve` for the same database is running (e.g. the MCP server of an active agent session), `cartog index` skips its own LSP pass (avoiding the language-server cold start (~20-40s for rust-analyzer)) and defers edge resolution to the serve peer's warm servers, which catch up on the server's next `cartog_index` call. In human mode the deferral prints a `note:` on stderr; under `--json`, stderr stays note-free and the result carries `lsp_deferred_to_peer: true` instead. The deferral never applies to a first-ever index. `--force` always runs the LSP pass locally.

Files whose language cartog doesn't support are reported, not silently dropped: on a mixed repo the summary adds a line like `12 files in unsupported languages not indexed (8 .scala, 4 .ex)`. The `--json` output carries the same data as `files_unsupported` (count) and `unsupported_by_ext` (`[ext, count]`, descending). cartog's own database sidecars (`.cartog.db*`, `db.sqlite*`) are excluded from the tally.

On a TTY a spinner shows the live phase with a climbing counter (`parsing M/N files`, `storing M/N files`, `resolving M/N edges with LSP`). Press **Ctrl-C** to cancel: indexing stops at the next file/edge-window boundary (including mid-LSP, the slowest phase), the whole pass rolls back so the index is left unchanged, and cartog prints `Indexing cancelled; the index was left unchanged.` Because the pass is one transaction, a re-run redoes it from scratch (it does not resume mid-pass). One caveat: a Ctrl-C while a language server is still starting up is only noticed once startup finishes (up to `CARTOG_LSP_READY_TIMEOUT_SECS`, default 20s).

Off a TTY (scripts, CI, captured output) `cartog index` prints no progress by default; set `CARTOG_PROGRESS=1` for a plain line on each phase change and every 5 s while a phase runs, with the current counters (a phase shorter than the 200 ms poll can go unprinted). See [config.md](config.md#environment-variables).

`--rag` runs the graph pass, then embeds every symbol that has no embedding. It does not run a
second graph pass.

| Case | Behaviour |
|------|-----------|
| With `--force` | Re-inserting the files drops their embeddings, so all symbols are embedded again |
| `--json` | The index fields stay top-level, plus a `rag` object (`symbols_embedded`, `symbols_skipped`, `total_content_symbols`) |
| Embedding fails | Non-zero exit. The graph is already saved: fix the cause, then run `cartog rag index` |
| Provider fails on every symbol | Non-zero exit |
| Provider answers but refuses every symbol left to embed | Exit 0 with a warning. Those symbols have no embedding |
| Ctrl-C while embedding | Exit 0, the graph is saved, `rag` is absent from `--json`. Re-run to finish |

Without `--rag`, `cartog index` does not embed. On a repo that has embeddings, it drops the embedding of every symbol whose body changed, so those symbols have no vector until the next `cartog rag index` or a `cartog serve --watch` / `cartog watch` embed pass. After editing code, `cartog rag index` alone brings both the graph and the embeddings up to date: it runs the same incremental graph refresh first (heuristic edge resolution, no LSP pass), then embeds. See `cartog rag index` in [usage.md](../usage.md).

**Consent gate.** On a project with no `.cartog.toml` and no existing index, `cartog index` (and `cartog rag index`, `cartog watch`) refuse rather than create a `.cartog/` for a project you haven't opted into. Run `cartog init` first (then index), or set `CARTOG_AUTO_INIT=1` to index with defaults without writing a config file. An existing index, or any present `.cartog.toml`, also grants consent. See [config.md § Index-creation consent gate](config.md#index-creation-consent-gate).

### `cartog search <query> [--kind <kind>] [--file <path>] [--limit N] [--all]`

Find symbols by partial name, use this when you know roughly what you're looking for but need the exact name before calling `refs`, `callees`, or `impact`.

```bash
cartog search validate                       # prefix + substring match
cartog search validate --kind function       # functions only
cartog search config --file src/db.rs        # scoped to one file
cartog search parse --limit 5               # cap results
```

```text
function  validate_token    auth/tokens.py:30
function  validate_session  auth/tokens.py:68
function  validate_user     services/user.py:12
```

Results ranked: exact match → prefix → substring. Case-insensitive. Max 100 results.

Available `--kind` values: `function`, `class`, `method`, `variable`, `import`, `interface`, `enum`, `enum-member`, `type-alias`, `trait`, `module`, `document`, `macro`, `component`.

#### Searching the machine's other projects (`--all`)

`--all` answers "which project defines this?" when you do not know which
repository to look in. It searches this machine's **other** indexed projects
(the current one is covered by a plain `cartog search`):

```bash
cartog search CreateOrder --all                          # every eligible project
cartog search Shift --all --under ~/work                    # only that subtree
cartog search Shift --all --under ~/work --lang ruby        # and only Ruby projects
cartog search Widget --all --max-projects 25                # search at most 25 projects
```

```text
3 matches for 'CreateOrder' across 2 of 7 projects:

order-service (/home/u/work/order-service)
  Order creation, tracking, and fulfilment.
  CreateOrder              internal/order/order.go:41
  --db /home/u/work/order-service/.cartog/db.sqlite

api-gateway (/home/u/work/api-gateway)
  CreateOrderInput         src/graphql/order.ts:18
  --db /home/u/work/api-gateway/.cartog/db.sqlite
```

**Fan-out, not consolidation.** The [registry](#cartog-projects-listaddscanforgetprune)
supplies the candidate database paths; each is opened **read-only** and queried
on its own, and results stay grouped under the project they came from. So:

- **Ranking is within a project only.** `in_degree` centrality is per-graph, so
  a flat cross-project ordering cannot be justified without a ranking benchmark
  that does not exist. The grouped output sidesteps the question rather than
  guessing.
- **Nothing is merged and nothing is written.** No combined database (a
  documented [non-goal](../explanation/project-registry.md#non-goals)), and a
  registry row grants discovery, not write access.

`--limit` applies **per project**, so output is bounded by
`limit x queried projects`. Every eligible project is queried, most symbols
first. `--max-projects N` is an optional cap (minimum 1, no maximum); the
output names the projects it skipped. A project that cannot be read is listed with the
**reason** (a schema drift, a corrupt file and a permission error need different
fixes) rather than silently skipped, including when *nothing* could be read, in
which case the output says the search could not run rather than reporting a
no-match that would read as "the symbol is not there". `--under` accepts `~` and `~/path`, a bare `~` is your home directory, while `~user` is left as written rather than guessing another account's home, and composes with
`--lang` as an AND.

`--file` is **not** combinable with `--all`: a path in one project means nothing
in another, so cartog rejects the pair rather than silently ignoring the filter.

To search the other projects by meaning, use
[`cartog rag search --all`](#cartog-rag-search-query---all).

### `cartog rag search <query> --all`

Semantic search over the machine's other indexed projects. The current project is not included.

```bash
cartog rag search "retry a failed payment" --all
cartog rag search "retry a failed payment" --all --under ~/work --lang go
```

- The query is embedded once. Every eligible project is searched.
- Results are grouped per project, each with a short snippet. `--limit` applies per project
  (default 3).
- Projects with a match are ordered by closest vector match, keyword-only ones last. This is a
  heuristic. The best 10 are shown and the others are named.
- A project with no embeddings, or with another embedding model, is matched by keyword only. The
  output says why.
- If the query cannot be embedded, every project is searched by keyword and ordered largest first.
- The re-ranker is not used.
- `--kind`, `--under`, `--lang` and `--max-projects` are accepted. Code symbols only unless
  `--kind` says otherwise.

### `cartog outline <file>`

Show all symbols in a file with their types, signatures, and line ranges. Use this instead of reading a file when you need structure.

```bash
cartog outline src/db.rs
```

```text
use anyhow  L1
use rusqlite  L2
class Database  L62-500
  method open(path: &str) -> Result<Self>  L64-72
  method insert_symbol(&self, sym: &Symbol) -> Result<()>  L130-148
  ...
```

### `cartog callees <name>`

Find what a function calls, answers "what does this depend on?".

```bash
cartog callees validate_token
```

```text
lookup_session  auth/tokens.py:37
TokenError      auth/tokens.py:39
ExpiredTokenError  auth/tokens.py:42
```

### `cartog impact <name> [--depth N]`

Transitive impact analysis, follows the caller chain up to N hops (default 3). Answers "what breaks if I change this?".

```bash
cartog impact validate_token --depth 3
```

```text
  calls  get_current_user  auth/service.py:40
  calls  refresh_token  auth/tokens.py:54
    calls  impersonate  auth/service.py:52
```

Indentation shows depth.

### `cartog context <task> [--tokens N]`

One-shot task bundle for an agent. Fuses three signals into one token-budgeted bundle of symbols and bodies:

- hybrid search seeds for the task text
- 1-hop neighbors of the top 3 seeds (default)
- centrality of the seed files

Default budget is 6000 tokens.

```bash
cartog context "add rate limiting to the login endpoint" --tokens 4000
```

### `cartog trace <from> <to> [--depth N]`

Shortest call path between two symbols. Search runs forward over static `calls` edges only. Each hop shows its body inline. Default maximum path length is 8.

```bash
cartog trace login_handler validate_token
```

### `cartog refs <name> [--kind <kind>]`

All references to a symbol (calls, imports, inherits, type references, raises). Optionally filter by edge kind.

```bash
cartog refs UserService                  # all reference types
cartog refs validate_token --kind calls  # only call sites
```

```text
imports  ./service  routes/auth.py:3
calls    login  routes/auth.py:15
inherits AdminService  auth/service.py:47
references  process  routes/auth.py:22
```

Available `--kind` values: `calls`, `imports`, `inherits`, `references`, `raises`, `implements`, `type-of`.

### `cartog hierarchy <class> [--mermaid]`

Show inheritance relationships involving a class, both parents and children.
Add `--mermaid` for a `graph TD` diagram you can paste into a PR or doc.

```bash
cartog hierarchy AuthService
cartog hierarchy AuthService --mermaid
```

```text
AuthService -> BaseService
AdminService -> AuthService
```

With `--mermaid`:

```text
graph TD
    AuthService["AuthService"] --> BaseService["BaseService"]
    AdminService["AdminService"] --> AuthService["AuthService"]
```

### `cartog deps <file> [--mermaid]`

List symbols imported by a file, answers "what does this file depend on?".
Add `--mermaid` for a `graph LR` diagram rooted at the file.

```bash
cartog deps auth/service.py
cartog deps auth/service.py --mermaid
```

```text
validate_token  L5
generate_token  L5
User            L6
```

With `--mermaid`:

```text
graph LR
    auth_service_py["auth/service.py"]
    auth_service_py --> validate_token["validate_token (L5)"]
    auth_service_py --> generate_token["generate_token (L5)"]
    auth_service_py --> User["User (L6)"]
```

### `cartog stats [--savings]`

Summary of the index, file count, symbol count, edge resolution rate. Pass
`--savings` to instead show per-tool query counts and estimated tokens saved
versus a grep+read baseline (or use the [`cartog savings`](#cartog-savings)
top-level alias).

```bash
cartog stats
cartog stats --savings
```

```text
Files:    42
Symbols:  387
Edges:    1204 (891 resolved)
Languages:
  python: 30 files
  typescript: 12 files
Symbols by kind:
  function: 142
  method: 98
  class: 45
  import: 62
  variable: 40
```

When the WAL file is over 256 MiB, the output starts with a `Warning: WAL file is ...` line and
`--json` carries `wal_bytes`. `cartog_stats` carries `wal_bytes` too, and `cartog doctor` marks the
database row as a warning. See [troubleshooting](../troubleshooting.md#warning-wal-file-is-n-mib).

On an unindexed repo all counts are `0` and the output ends with
`Index is empty, run \`cartog index .\` to build the code graph.`

### `cartog savings`

Per-tool query counts + an estimated tokens-saved figure versus a grep+read
baseline (~1,420 tokens/query, drawn from the benchmark suite). Visible alias
of `cartog stats --savings`, promoted to a top-level verb so day-to-day
savings are one keystroke away.

```bash
cartog savings
cartog --json savings
```

```text
cartog · my-project · 5 queries

████████░░  ~83% tokens saved

Without cartog    ~8.5k tokens   (~1700 / query)
With cartog       ~1.4k tokens   (~280 / query)
──────────────────────────────────────────────
Saved             ~7.1k tokens   (~1420 / query)

By tool (call counts):
     2  search
     1  impact
     1  map
     1  refs

Baseline: ~1700 tokens for an equivalent grep+read sweep vs cartog's ~280.
Measured across 13 benchmark scenarios (see benchmarks/scenarios/).
```

The header line is `cartog · <project> · <N> queries`, where `<project>` is
the directory holding `.cartog/`. **By tool** lists *call counts*, not per-tool
token savings, every tool uses the same baseline (1,420 tokens saved per
call), so the breakdown shows which navigation patterns the user actually
relies on, not which one saved the most.

Only queries that returned a non-empty result count toward the totals.
Empty-index calls, typo'd symbol names, and "no such file" outline calls are
skipped so the figure reflects real work, not zero-value pings.

Data comes from a local `query_log` table inside `.cartog/db.sqlite`. Nothing
leaves the machine; no query payloads are recorded, only the tool name, call
surface (`cli` / `mcp`), and a timestamp. Secondary read-only MCP attaches
skip the write (they can't write at all), so multi-MCP-server setups *under-*
report secondary traffic rather than double-counting it.

**JSON schema** (`cartog --json savings`): v0.18+ adds `tokens_used_cartog`,
`tokens_used_grep`, and `percent_saved` to the existing
`{by_tool, by_source, total_queries, estimated_tokens_saved, baseline_delta}`.
Consumers must not parse with `deny_unknown_fields`, additive fields are
expected as the metric evolves.

### `cartog push [--remote <s3-url>]`

Upload the local index DB to S3-compatible storage. See [../how-to/set-up-s3-sync.md](../how-to/set-up-s3-sync.md) for the full guide.

```bash
cartog push                                       # uses [remote].url
cartog push --remote s3://team-bucket/main.sqlite # explicit override
```

### `cartog pull [--remote <s3-url>] [--force] [--no-sign-request]`

Download a prebuilt index from S3-compatible storage. See [../how-to/set-up-s3-sync.md](../how-to/set-up-s3-sync.md) for the full guide.

```bash
cartog pull                              # uses [remote].url
cartog pull --remote s3://b/k.sqlite     # explicit override
cartog pull --force                      # overwrite even while peer is using the DB
cartog pull --no-sign-request            # anonymous (public-bucket) pull
```

### Minimal build (drop default features)

Users who want the smallest possible binary, or who run in fully air-gapped
environments, can drop the default features and add back only what they need:

```bash
cargo install cartog --no-default-features                 # drops LSP, S3, Ollama, OpenAI
cargo install cartog --no-default-features --features lsp   # keep LSP only (still drops OpenAI)
```

A binary built without `remote-s3` refuses `cartog push` and `cartog pull` with
a clear error pointing at the reinstall command.

### `cartog map [--tokens N] [--mermaid]`

Token-budget-aware codebase summary, file tree + top symbols ranked by reference count (in-degree centrality). Add `--mermaid` for a `graph TD` rooted at "Repo"; the token budget still applies (the renderer stops adding nodes before it overflows).

```bash
cartog map                    # default 4000 tokens
cartog map --tokens 2000      # compact summary
cartog map --tokens 8000      # detailed summary
cartog map --mermaid          # paste-into-PR diagram
```

```text
# Codebase Map (42 files)

  src/auth/tokens.py
  src/auth/service.py
  ...

# Top Symbols (by reference count)

src/auth/tokens.py:
  function validate_token(token: str) -> bool  L30-45  (15 refs)
  function generate_token(user_id: int) -> str  L10-28  (9 refs)
src/auth/service.py:
  class AuthService  L8-95  (12 refs)
  ...
```

Phase 1 shows the file tree; phase 2 fills remaining budget with symbols ordered by centrality (most-referenced first). Use `--json` for structured output.

With `--mermaid`:

```text
graph TD
    repo["Repo"]
    repo --> auth_service_py["auth/service.py"]
    repo --> auth_tokens_py["auth/tokens.py"]
    auth_tokens_py --> auth_tokens_py__validate_token["validate_token (function)"]
    auth_tokens_py --> auth_tokens_py__generate_token["generate_token (function)"]
    ...
```

`--json` wins over `--mermaid` when both are set.

### `cartog changes [--commits N] [--kind <kind>]`

Show symbols affected by recent git changes, answers "what code changed recently?".

```bash
cartog changes                        # last 5 commits + working tree
cartog changes --commits 10           # last 10 commits
cartog changes --kind function        # only functions that changed
```

```text
27 files changed in last 5 commits, 158 symbols affected

src/commands.rs:
  function open_db() -> Result<Database>  L14-16
  function cmd_index(path: &str, force: bool, json: bool) -> Result<()>  L62-75
  ...

2 changed files not in index:
  Cargo.lock
  .gitignore
```

Symbols are grouped by file. Files changed but not indexed (e.g., lock files, config) are listed separately. Markdown files (`.md`) are now indexed as document sections.

### `cartog doctor`

Check that all requirements are met and everything is working. Validates the environment based on the current configuration.

```bash
cartog doctor
```

```text
  [+] git: git repository at /home/user/project
  [+] config: loaded from /home/user/project/.cartog.toml
  [+] paths:
      project root:  /home/user/project
      config:        /home/user/project/.cartog.toml
      database:      /home/user/project/.cartog/db.sqlite
      state file:    /home/user/.local/state/cartog/state.toml
      registry:      /home/user/.local/state/cartog/projects.sqlite
      model cache:   /home/user/.cache/cartog/models
      install:       release-tarball (x86_64-unknown-linux-gnu)
  [+] database: 42 files, 387 symbols at /home/user/project/.cartog/db.sqlite
  [+] lsp: servers found for rust, python, typescript
  [+] embedding: local model cached
  [+] reranker: jinaai/jina-reranker-v1-turbo-en cached
  [+] remote: not configured (local-only)
  [+] description: "Invoice generation and payment reconciliation." (config)
  [+] version: 0.34.2 is up to date

All 10 checks passed
```

**Checks performed:**

| Check | OK | Warn | Error |
|-------|-----|------|-------|
| git | Inside a git repo | - | Not a git repo |
| config | `.cartog.toml` found and parsed | No config file (using defaults) | - |
| paths | Always, an inventory row, not a health check | - | |
| database | DB exists with indexed data | DB empty or missing, or WAL file over 256 MiB | DB cannot be opened |
| lsp | A server is available for every indexed language | A server is missing, or clangd has no compile database | - |
| embedding | Local model cached / Ollama reachable | Local model not downloaded | Ollama unreachable / unknown provider |
| reranker | Model cached / disabled | Model not downloaded | Unknown provider |
| remote | Not configured, or the bucket is reachable | `url` empty, unreachable, or config rejected | `[remote]` set but built without `remote-s3` |
| description | `[project] description` or a `README.md` paragraph is available | No description from either source | - |
| version | Up to date, or the check is disabled/unreachable | A newer stable release exists | - |

Exits with code 1 if any check is an error. Supports `--json` for structured output.

**`description`** is advisory only, never an error: a project with no description still indexes
and registers normally, but `cartog_list_projects` and `cartog projects list` show nothing to
route on for it. Fix it with a `[project] description` line or a README opening paragraph, then
`cartog index` (see [config.md § Project identity](config.md#project-identity-project)).

**`version`** queries the GitHub releases API with an 800 ms timeout, much
shorter than the 5 s `cartog self update` allows, because there waiting for an
answer *is* the task, while doctor is what you run when something is already
broken. A failed probe reports `latest unknown` and stays OK: being offline is
not a broken environment. It is also the last check to run, so every local row
is computed before the probe starts. Measured: ~0.1 s normally, ~0.8 s worst
case on a blackholed network. Set `CARTOG_NO_UPDATE_CHECK=1` to skip the
request entirely, or `CARTOG_GITHUB_API_URL` to point at a mirror.

**`paths`** is informational: it collects every location a bug report needs
(project root, config, database, state file, project registry, model cache, install source and
target triple) into one block. In `--json` these are discrete strings under
`details`, not a newline-joined message.

**`lsp`** only reports languages the project has actually indexed, so it never
nags about a language you do not use. Languages resolved by heuristics alone
(Markdown) are skipped. A `[lsp.<lang>] command` override counts as available
without a `PATH` probe, since the binary usually lives in a container. A language with several
candidate servers (Ruby: `ruby-lsp`, `solargraph`) lists all of them, since they
carry different minimum runtimes. When C or C++ is indexed and `clangd` is
reachable, it also checks for a `compile_commands.json` or `compile_flags.txt`
covering the directories that actually hold the C/C++ sources, walking up to the
project root, a polyglot repo (a Rust workspace with a C fixture, a vendored
native dependency) is never asked for a compile database at a root where one
would be meaningless. Without a compile database clangd guesses bare flags and
most cross-file includes go unresolved. The row is
absent from builds compiled `--no-default-features` (no `lsp` feature).

### `cartog watch [path] [--debounce N] [--rag] [--rag-delay N] [--json]`

Watch for file changes and auto-re-index. Keeps the code graph fresh during development.

```bash
cartog watch                          # watch CWD; auto-embeds if the repo already has embeddings
cartog watch src/                     # watch subdirectory
cartog watch --rag                    # force auto-embed (even on a not-yet-embedded repo)
cartog watch --rag --rag-delay 60     # embed after 60s of inactivity
cartog watch --debounce 10            # 10s debounce window
cartog watch --json                   # NDJSON event stream on stdout
```

The watcher runs an initial incremental index on startup, then re-indexes when supported source files change. Changes are debounced (default 5s) to avoid re-indexing on every keystroke and to absorb bulk file changes (e.g. `git pull`).

Auto-embed is on when the repo already has embeddings (auto-detected from the DB), forced by `--rag`, or set via `[embedding] auto_embed` / `CARTOG_WATCH_RAG`; otherwise off. When on, embedding is deferred until `--rag-delay` seconds (default 30) have elapsed without new file changes, batching all pending symbols in one pass. A symbol whose body is edited has its stale embedding invalidated on re-index, so it is re-embedded on the next pass.

With `--json`, every lifecycle event is emitted as one NDJSON record on stdout (`started`, `reindex`, `reindex_failed`, `rag_embedded`, `rag_failed`, `shutdown`). Human-readable tracing still goes to stderr.

Press Ctrl+C to stop. Pending RAG embeddings are flushed before exit.

### `cartog serve [--watch] [--rag] [--federated]`

Start cartog as an MCP server over stdio. See [mcp-tools.md](mcp-tools.md) for client configuration and tool reference.

```bash
cartog serve                  # MCP server only
cartog serve --watch          # MCP server + watcher; auto-embeds if the repo has embeddings
cartog serve --watch --rag    # force auto-embed even on a not-yet-embedded repo
cartog serve --federated      # also expose cross-project access (off by default)
```

`--federated` gives full cross-project access: `cartog_list_projects`, `cartog_search_all` and the
`project` argument of the read tools. Off by default. `CARTOG_MCP_FEDERATED=1` (the Claude Code
plugin's option) does the same. `[mcp] federated = true` in `.cartog.toml` only lists and searches
other projects by symbol name. See
[mcp-tools.md](mcp-tools.md#enabling-the-cross-project-tools).

When `--watch` is passed, a background file watcher keeps the code graph up to date as you edit, and (when the repo already has embeddings) refreshes RAG embeddings on a deferred timer, no `--rag` needed. The MCP server and watcher share the same SQLite database via WAL mode (concurrent readers are safe).

**Degraded start (consent gate).** Unlike the one-shot creators, `cartog serve` never refuses, on a project with no `.cartog.toml` and no index, it starts **degraded**: it creates no `.cartog/`, read tools return empty results, the 2 write tools refuse, and `cartog_stats` reports `"degraded": true` with a "run `cartog init`" banner. With `--watch`, the watcher pre-builds the index the moment a `.cartog.toml` appears (or an existing DB / `CARTOG_AUTO_INIT` is detected); the **running** server stays degraded until the client relaunches it, at which point the index is already built. See [config.md § Index-creation consent gate](config.md#index-creation-consent-gate).

#### Multiple `cartog serve` instances on the same project

Opening two Claude Code windows on the same project (or running `cartog serve` in a terminal while a Claude Code window has its own MCP child) is supported via **single-writer election**:

- The first instance acquires `<state_dir>/serve-<hash>.pid` atomically (O_EXCL) and runs as **primary**, owns the file watcher, exposes every MCP tool (16, or 18 with `--federated`). The `<hash>` is a 16-char SHA-256 prefix of the canonical DB path, so two cartog peers on different projects coexist without colliding on the same slot.
- Subsequent instances see the held lock, attach **read-only** (no migrations), and expose every tool but the two indexing ones. The two indexing tools (`cartog_index`, `cartog_rag_index`) return a clear error pointing at the primary; queries (`cartog_search`, `cartog_rag_search`, etc.) and `cartog_update` (which arms a machine-level deferred update, not a DB write) work normally. `cartog_stats` includes `"role": "read-only"` so you can tell which is which.
- If the primary process dies (Cmd-Q, `kill`, crash), the secondary's background promoter detects this within ~10s, validates the on-disk schema hasn't drifted, atomically acquires the lock, and takes over without restart. The two indexing tools become available on what was the secondary; its tool count is otherwise unchanged.

Escape hatches:

| Env var | Effect |
|---|---|
| `CARTOG_SINGLE_WRITER=0` | Disables election. Every `cartog serve` opens RW; the migration busy-retry is the only defense against the rare race window. |
| `RUST_LOG=info` | Restores `info`-level tracing in MCP-child mode (defaults to `warn` when stderr is not a TTY so info lines don't surface as `[ERROR]` in the parent's log). |

`<state_dir>` resolves to the platform's standard state directory (via the `directories` crate):

| OS | Path |
|----|------|
| Linux | `$XDG_STATE_HOME/cartog/` (default `~/.local/state/cartog/`) |
| macOS | `~/Library/Application Support/io.cartog.cartog/` |
| Windows | `%LOCALAPPDATA%\cartog\cartog\data\` |

The directory holds `state.toml` (used by `cartog self update`) and PID lock files for live long-lived commands. Slots are scoped per DB so peers in different projects coexist:

- `serve-<hash>.pid`, `cartog serve` (the MCP server)
- `watch-<hash>.pid`, `cartog watch` or the `serve --watch` background watcher

`<hash>` is a 16-char SHA-256 prefix of the canonical DB path. On every `cartog serve` / `cartog watch` startup, stale PID files (whose recorded process has exited) are reaped automatically, no manual cleanup needed.

### `cartog init [--dry-run]`

Scaffold a `.cartog.toml` template in the current project. That's all it does. The next-steps hint points at `cartog ide` (MCP wiring) and `cartog index` (build the graph).

```bash
cartog init                  # scaffold .cartog.toml
cartog init --dry-run        # preview without writing
```

`cartog init` never overwrites an existing `.cartog.toml`. Re-running is a no-op (still prints the next-steps hint, useful when you've forgotten the next verb).

### `cartog ide [--client <name>] [--scope project|user|all] [-y] [--dry-run] [--no-watch] [--remove] [--rules]`

Wire `cartog serve` into one or all MCP-compatible editors. `cartog ide`, `cartog install` and `cartog uninstall` are the only verbs that touch editor configs.

```bash
cartog ide                          # all installed clients, all scopes (interactive picker)
cartog ide --client cursor          # one client
cartog ide --scope project          # only project-scoped (.mcp.json, .cursor/, .vscode/, .kiro/, ...)
cartog ide --remove                 # pick configs to take cartog out of (see `cartog uninstall`)
cartog ide --rules                  # also write agent rule files (see "Agent rule files" below)
cartog ide --scope user             # only user-scope clients
cartog ide --dry-run                # preview with before/after diff
```

Example output (`cartog ide --client cursor --dry-run`):

```text
+ cursor (project, /your/repo/.cursor/mcp.json): would create
  --- after ---
    {
      "mcpServers": {
        "cartog": { "command": "cartog", "args": ["serve", "--watch"] }
      }
    }
+ cursor (user, ~/.cursor/mcp.json): would create
  --- after ---
    {
      "mcpServers": {
        "cartog": { "command": "cartog", "args": ["serve", "--watch"] }
      }
    }

2 files: 2 created, 0 updated, 0 unchanged, 0 skipped, 0 errors
Dry run only. Re-run without --dry-run to apply.
```

For `cartog ide --client claude-code --dry-run`, both project (`.mcp.json`) and user (`~/.claude/settings.json`) entries are previewed, and `args` includes `--watch` by default.

Supported clients: `claude-code` (project + user), `claude-desktop`, `cline`, `cline-cli`, `codex`, `copilot-cli`, `cursor` (project + user), `gemini`, `kilo` (project + user), `opencode`, `qwen` (project + user), `roo` (project + user), `vscode` (project + user), `windsurf`, `zed`, `antigravity`, `kiro` (project + user), `hermes`. User-scope clients whose config dir is missing are skipped. With no client named, the `kilo`, `qwen` and `roo` project files are written only when their folder (`.kilo/`, `.qwen/`, `.roo/`) exists in the repo or the client is detected for the user; for `cursor`, `qwen`, `kilo` and `copilot-cli`, a home folder holding only `skills/` does not count as an install. The `cline` and `roo` VS Code extension rows are skipped when VS Code's user dir is missing, even when named. On an existing entry, cartog rewrites only the fields it owns (`command`, `args`, `type`), so enable toggles, tool approvals, `env` and `timeout` set in the client survive.

#### Agent rule files: `--rules`

`--rules` also writes one rule file per agent that reads a rules directory, so the agent
prefers cartog's tools over grep + read. The text is the snippet in
[agent-snippet.md](../agent-snippet.md), with the header each agent needs to load it on
every session:

| Client | Rule file | Header |
|---|---|---|
| `cursor` | `.cursor/rules/cartog.mdc` | `alwaysApply: true` |
| `windsurf` | `.windsurf/rules/cartog.md` | `trigger: always_on` |
| `kiro` | `.kiro/steering/cartog.md` | `inclusion: always` |
| `cline` | `.clinerules/cartog.md` | none |
| `roo` | `.roo/rules/cartog.md` | none |
| `antigravity` | `.agents/rules/cartog.md` | `trigger: always_on` |
| `claude-code` | `.claude/rules/cartog.md` | none |
| `vscode` | `.github/instructions/cartog.instructions.md` | `applyTo: '**'` |

- **Project files only:** rule files go in the repo, never in your home.
  - `--rules` with `--scope user` is an error.
  - So is `--rules` run from your home directory, where `~/.claude/rules/` and `~/.kiro/steering/` would apply to every project.
  - Both exit 1 before writing anything.
- **Which agents:** a named or picked client always gets its file.
  - With no client named, only agents in use get one: CLI on `PATH`, user config or app folder present, or the rules directory already in the repo.
  - Folders cartog creates for MCP (`.cursor/`, `.kiro/`, `.roo/`) do not count.
  - A named client with no rules directory (e.g. `zed`) gets a skipped step pointing at the snippet.
- **Ownership:** cartog writes a marker line (`<!-- Managed by cartog: ... -->`) into each file.
  - It rewrites or deletes only files holding that line.
  - A file at the same path without it (for example one you copied from the snippet) is left as is and reported skipped.
  - Delete the marker line to keep your own edits.
- **Re-runs:** an identical file is not rewritten; a cartog file with older or edited text is overwritten. A run without `--rules` never touches rule files.
- **Skipped to protect your rules:**
  - `roo`: a `.roorules` or `.clinerules` file with nothing in `.roo/rules/`, since Roo Code stops reading that file once `.roo/rules/` has one. Copy its content into a file under `.roo/rules/` (copy, not move: Cline also reads `.clinerules`).
  - `cline`: `.clinerules` is a file, not a directory.
- **JSON:** each step carries `file_kind`, `mcp_config` or `rule`.
- **Removal:** `cartog uninstall` deletes them (see below).

### `cartog install [client ...] [--scope ...] [--dry-run] [--no-watch] [--rules]`

Friendlier shape of `cartog ide`, takes editors as positional args
(brew/npm/pip/cargo convention) and is always non-interactive. Safe to call
from scripts and agents (no picker, no `--yes` required).

```bash
cartog install cursor                 # one editor
cartog install cursor vscode codex    # several editors at once
cartog install                        # all detected editors
cartog install cursor --dry-run       # preview without writing
cartog install claude-code --no-watch # wire Claude Code without --watch
cartog install cursor --rules         # also write .cursor/rules/cartog.mdc
```

Same supported-client list as `cartog ide`. For the interactive multi-select
picker (useful at a fresh-machine setup), use `cartog ide` directly.

### `cartog uninstall [client ...] [--scope ...] [--dry-run]`

Take the `cartog` MCP entry out of editor configs, and delete the rule files
`--rules` wrote: the mirror of `cartog install`, positional and non-interactive.
`cartog ide --remove` does the same with a picker that lists only the files
holding cartog.

```bash
cartog uninstall                      # every config in scope that holds cartog
cartog uninstall cursor qwen          # named editors only
cartog uninstall --scope project      # only in-repo files
cartog uninstall --dry-run            # preview the removal (before/after diff)
cartog ide --remove                   # interactive: pick the configs to clean
```

`cartog ide --remove` asks before removing anything. Without a terminal (an
agent's shell, CI) or with `--json`, it refuses unless `--yes`, `--client` or
`--dry-run` is given; scripts should call `cartog uninstall`.

Example output (`cartog uninstall`):

```text
- claude-code (project, /your/repo/.mcp.json): removed
- cursor (project, /your/repo/.cursor/mcp.json): removed

33 files: 2 removed, 31 not wired, 0 skipped, 0 errors
```

- **Scope of the edit:** only the `cartog` entry is removed, whatever it holds (custom args, env, approvals). Other servers and keys keep their values. An emptied server map stays as `{}`.
- **No configs created or deleted:** a missing config is reported "not wired", and folders `cartog install` created (`.cursor/`, `.qwen/`, ...) stay.
- **Rule files:** a rule file holding cartog's marker line is deleted, and its directory stays. One without the marker is left in place and reported skipped. `--scope user` leaves rule files alone.
- **No client named:** every config in scope that holds cartog is cleaned, whether or not its editor is detected as installed.
- **Codex:** only this project's `[mcp_servers.cartog-<slug>-<hash8>]` section is removed; other projects keep theirs, and a comment written above the removed section moves to the next one.
- **Kilo:** every `kilo.jsonc` / `kilo.json` present (and the user-level `config.json`) is checked, since install wrote to whichever existed at the time.
- **Symlinks and permissions:** a symlinked config is edited at its target, and a rewritten file keeps its mode (`install` does the same).
- **Unreadable files:** invalid JSON/TOML/YAML or a JSONC file with comments is left untouched and reported as skipped; remove the entry by hand.
- **Formatting:** TOML keeps its comments and layout; JSON and YAML files are rewritten, as on install.
- **Output:** with nothing to remove it prints `cartog is not wired in any config in scope.` and exits 0. `--json` reports every config with `"operation": "remove"` and a `removed` status. Exit code is 1 when a file cannot be read or written, or when a named client has no config at the requested scope (e.g. `cartog uninstall codex --scope project`).

### `cartog config`

Print the resolved configuration (merged defaults, `.cartog.toml`, and env overrides).

```bash
cartog config            # human-readable
cartog config --json     # JSON for scripts
```

Useful for verifying `[rag]` tuning, watch debounce, and provider selection without running a full command. Also shows `[mcp] federated` (the config value and whether it is the default) and the resulting cross-project access: off, names or full, and the resolved `[project]` name and description (or `(none)` when neither `.cartog.toml` nor `README.md` supplies one), each labeled with its source. `cartog config` bails when the config was rejected rather than showing defaults, so it never misreports a broken `[project]` section as an absent one, see [config.md § Project identity](config.md#project-identity-project).

### `cartog completions <shell>`

Generate shell completion scripts for `bash`, `zsh`, `fish`, `powershell`, or `elvish`.

```bash
cartog completions zsh   > ~/.zfunc/_cartog
cartog completions bash  > /usr/local/etc/bash_completion.d/cartog
cartog completions fish  > ~/.config/fish/completions/cartog.fish
```

### `cartog manpage`

Emit a `roff` man page on stdout. Intended for packagers and distro maintainers.

The output filename **must** end in `.1` (the section-1 extension `man` looks
for) and the target directory must exist:

```bash
sudo mkdir -p /usr/local/share/man/man1
cartog manpage | sudo tee /usr/local/share/man/man1/cartog.1 > /dev/null
man cartog
```

On macOS the path is the same. On Linux distros some packagers prefer
`/usr/share/man/man1/`; either works as long as it is on `MANPATH`.

### `cartog projects <list|add|scan|forget|prune>`

Inspect the machine-local registry of indexed cartog projects. This is how a session in one
repository discovers the *other* projects indexed on the same machine, where their databases
live and roughly what they hold, without merging their code graphs.

Every `cartog index`, `cartog rag index`, `cartog pull`, `cartog watch` re-index, and
`cartog serve` startup records its project here. Nothing is recorded for a project cartog was
not allowed to index (see the [index-creation consent gate](config.md#index-creation-consent-gate))
or for a `serve` running degraded.

```bash
cartog projects list                # every indexed project on this machine
cartog projects list --json         # same, machine-readable
cartog projects add [PATH]          # register an existing index without re-indexing it
cartog projects scan <DIR>          # register every indexed project under DIR
cartog projects scan <DIR> --dry-run  # report what would be registered, write nothing
cartog projects forget <target>     # drop one row; the project's index is untouched
cartog projects prune               # drop rows whose database file is gone
cartog projects prune --dry-run     # report what would be dropped, change nothing
```

`list`, `forget` and `prune` are **read/maintenance** commands over the registry, not over any
project index: they take no `--db`, never create a `.cartog/`, and work from any directory, 
including one that was never indexed.

#### Backfilling projects indexed earlier (`add` / `scan`)

Because registration rides on a write, **a project indexed a while ago and untouched since does
not appear**. Opening it again in an editor re-registers it for free (the plugin launches
`cartog serve --watch`, and a `serve` startup records the project). `add` and `scan` are for
making a whole fleet visible now instead of repo-by-repo:

- **`add [PATH]`** registers one project (default: the current directory). It reads the counts
  off the index that is already there and **refuses when there is no index**, it registers an
  existing index, it never creates one, so it cannot put a row in the registry describing
  nothing.
- **`scan <DIR>`** walks **only the directory you name** (never `$HOME` by default) and
  registers every indexed project it finds. `--depth N` bounds the walk (default `2`), and
  `--dry-run` prints what it would register without writing. Symlinked directories are not
  followed, and dependency/build sinks (`node_modules`, `target`, `vendor`, dotdirs, …) are
  skipped.

Both open the project's database **read-only**: a backfill never migrates a schema and never
takes a write lock on a project you have open elsewhere. A database on an older graph schema
cannot be measured, so its row is written from the metadata alone, it appears with `?` counts
and a `stale-schema` marker (see the marker table below), which is precisely when
being able to find it matters.

Neither stamps `last_indexed`: nothing here indexed anything, so the row reads `never` rather
than claiming a month-old graph is fresh. The counts, languages, name and description are all
recorded, so a backfilled project is immediately routable.

Each project shows its **display name**, `[project] name` from that project's `.cartog.toml`
if set, else the root directory's basename, and, when known, a one-line **description**,
suffixed `(readme)` when it was inferred from `README.md` rather than declared in config. A
project with no description from either source shows none; see
[`cartog doctor`](#cartog-doctor) for the advisory. `--json` adds `"description"` and
`"description_source"` (`"config"` or `"readme"`), both omitted when the project has no description; `"name"` is the display name described
above. See [config.md § Project identity](config.md#project-identity-project) for how the name
and description are resolved, and [project-registry.md](../explanation/project-registry.md#step-3--self-populated-description)
for when the registry refreshes them.

`forget` accepts a project id, root path, database path, or name, including the declared
`[project] name`. A **name** is only acted on when it identifies exactly one project: two
workspaces each holding an `api` directory produce two rows named `api`, so an ambiguous name
drops nothing and lists the candidate ids instead.

**Markers** shown beside each project:

| Marker | Meaning |
|--------|---------|
| `live` | A `cartog serve` / `cartog watch` peer currently holds this project's lock. Advisory only. |
| `stale-schema vN` | The index was written at schema vN, not this binary's. It still lists (the cached counts are the last thing known true) but querying it needs a re-index. |
| `missing` | The database file is gone. A `prune` candidate. |
| `embed-mismatch` | This project's embedding provider/model/dimension differs from the majority of your other projects, so its vectors are not comparable with theirs. |

An unknown count renders as `?`, never `0`: the registry caches what each trigger happened to
know, and "not known" is a different fact from "empty".

**Cross-project queries.** `db_path` is the actionable field, pass it to any cartog command:

```bash
DB=$(cartog projects list --json | jq -r '.projects[] | select(.name=="order-service").db_path')
cartog search CreateOrder --db "$DB"
cartog outline ship.go --db "$DB"
```

Set `CARTOG_REGISTRY` to relocate the registry (absolute paths only), or to an empty value to
disable it entirely, both reads and writes. See [config.md](config.md#environment-variables).

### `cartog self <update|version|rollback|migrate-db>`

Manage the installed cartog binary in place: upgrade, inspect, roll back, or migrate the on-disk DB layout.

```bash
cartog self update             # upgrade to the latest stable
cartog self update --check     # report whether an update exists; exit 1 if outdated
cartog self update --force     # update even while serve/watch processes run (macOS/Linux)
cartog self update --to 0.36.0 # target an exact version (also with --defer / --force)
cartog self version            # version + describe build string + target + install source + last check
cartog self rollback           # restore the previous binary saved at <bin>.old
cartog self migrate-db         # move legacy .cartog.db (+ -wal/-shm/.bak) into .cartog/
cartog self migrate-db --dry-run  # preview the planned moves without touching the filesystem
```

`cartog self update` refuses to overwrite a `cargo install cartog` binary (exit 3) and points at `cargo install cartog --force` instead. While `cartog serve`/`watch` processes run, it refuses (exit 6) and lists them; `--force` swaps anyway on macOS/Linux, and those processes keep the previous version until restarted. When the install directory is not writable it exits 5 with an installer command to run yourself. See [../how-to/update-cartog.md](../how-to/update-cartog.md) for the full procedural guide, and [exit-codes.md](exit-codes.md) for the exit-code matrix.

`cartog self migrate-db` refuses to overwrite an existing `.cartog/db.sqlite`, refuses to run while a peer cartog process (`serve` / `watch`) holds the lock **for this project's database** (a peer serving an unrelated project does not block it), and refuses to migrate a symlinked `.cartog.db`.

## Recommended Workflow

```text
cartog index .          # 1. build the graph
cartog search foo       # 2. discover exact symbol names
cartog refs foo         # 3. find all usages
cartog callees foo      # 4. see what it depends on
cartog impact foo       # 5. assess blast radius before changing
cartog index .          # 6. re-index after code changes
```

For semantic search, add the RAG pipeline:

```text
cartog rag setup        # one-time model download (~230MB)
cartog rag index        # embed symbols
cartog rag search "..."  # natural language queries
```

## Token Budget

All query commands accept `--tokens N` to limit human-readable output to approximately N tokens. Useful for LLM agents with limited context windows.

```bash
cartog --tokens 500 search validate        # cap output to ~500 tokens
cartog --tokens 200 outline src/db.rs      # compact file outline
cartog --tokens 1000 changes --commits 10  # budget-aware recent changes
```

Uses a `len / 4` byte-to-token approximation. Output is truncated at a character boundary with a notice. Ignored when `--json` is used (agents handle their own truncation with `--limit`).

## JSON Output

All commands accept `--json` for structured output. The flag can go before or after the subcommand:

```bash
cartog --json refs validate_token
cartog refs validate_token --json    # equivalent
cartog --json outline src/auth/tokens.py
cartog --json stats
```

Returns arrays of objects with fields like `name`, `kind`, `file_path`, `start_line`, `end_line`, `signature`, etc. Empty results return `[]`.

### Compact JSON (`--compact`)

`--compact` strips heavy, low-value fields from `--json` output to save agent tokens, while keeping every field needed to locate and rank a result. It is a no-op without `--json`.

```bash
cartog --json --compact rag search "authentication"   # ~60% smaller payload
```

Dropped in compact mode: symbol bodies (`content` in `rag search`/`trace`), `docstring`, and the `content_hash`/`subtree_hash` cache fields. Kept: `id`, `name`, `kind`, `file_path`, line/byte spans, `signature`, scores, `sources`, and edge `provenance`. `cartog context` is the exception, it keeps its inline bodies (already budgeted by `--tokens`), trimming only the per-entry symbol noise. The output stays valid JSON of the same shape (omitting optional fields), so it validates against the same schema as full output.

MCP tools are **compact by default** (agents are the consumer and the response cap already implies token pressure); set `CARTOG_MCP_COMPACT=0` to restore full bodies. There, `cartog_rag_search` and `cartog_trace` bound bodies to a ~500-byte snippet rather than dropping them, matching their "snippet excerpt" contract.

**Errors**: if the index doesn't exist yet, query commands print an error message and exit with a non-zero status. Run `cartog index .` first. If a symbol or file isn't found, the result is an empty array (not an error).
