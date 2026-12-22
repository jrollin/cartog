# cartog Configuration Reference

> CLI commands: [cli.md](cli.md) | MCP tools: [mcp-tools.md](mcp-tools.md)

## Database path resolution

cartog resolves the database path using the following priority (highest wins):

| Priority | Source | Example |
|----------|--------|---------|
| 1 | `--db` flag or `CARTOG_DB` env var | `cartog --db /tmp/proj.db index .` |
| 2 | `.cartog.toml` in the project | `[database]\npath = "..."` |
| 3 | Auto git-root detection | `<root>/.cartog/db.sqlite` (legacy `<root>/.cartog.db` still read if only it exists) |
| 4 | Current directory fallback | `.cartog/db.sqlite` in cwd |

Git-root detection (also the stop point of the `.cartog.toml` lookup) stops at the nearest folder holding a `.git` file (worktrees, submodules) or a `.git` directory with a `HEAD` file. A `.git` directory without `HEAD`, such as a hooks-only leftover, is not a repository root: an index previously created at such a folder is no longer picked up from its subfolders.

> **Migrating from `.cartog.db`**, older versions of cartog stored the database
> as `.cartog.db` at the project root. New installs default to
> `.cartog/db.sqlite`. Existing legacy files keep working (a one-shot warning
> is printed). Run `cartog self migrate-db` (add `--dry-run` to preview) to
> move the database and its WAL/SHM/backup siblings into `.cartog/`.

### Project config: `.cartog.toml`

Place `.cartog.toml` at the root of your project (or commit it to version control):

```toml
[database]
# Absolute path, or use ~ for home directory expansion
path = "~/.local/share/cartog/myproject.db"
```

This is useful when:
- Indexing from a parent directory that contains multiple projects
- Storing the DB outside the repo (e.g., to avoid committing it)
- Sharing a consistent DB location across team members via `.cartog.toml`

#### Another project's index is refused

cartog stops with an error when `[database] path`, or a `.cartog` symlink, leads to another
project's index. Nothing is read or written. `cartog projects add`, `projects scan` and worktree
seeding skip it too. `--db` and `CARTOG_DB` are your own choice and are never checked: use them to
share an index on purpose.

A database inside the project is always allowed. The project is the folder of the `.cartog.toml`
that sets the path, else the git root, else the current directory. Outside it, the owner of a
database is:

- the root recorded in the [project registry](../explanation/project-registry.md), when there is one
- else `<dir>`, for a database at `<dir>/.cartog/db.sqlite` where `<dir>` is a git root or holds a
  `.cartog.toml`

These owners are also allowed: the enclosing git repository (a monorepo package sharing its index)
and, from a linked worktree, the main checkout. A `[database] path` written as a `file:` URI is
refused.

#### Limits

This check stops the simple cases. It is not a complete boundary against a hostile repository.

- An index at a custom location is recognised only through the registry. Without a registry row
  (registry disabled, or a fresh machine) it is not protected.
- So is an index in a folder that is neither a git repository nor has a `.cartog.toml`.
- A folder inside a git repository, such as an unpacked archive, may use that repository's own
  index.
- With a custom location, `cartog index <other folder>` records that folder as the owner, and your
  project can then be refused. `cartog projects forget <db path>` clears it.

Do not run cartog in a repository you do not trust.

### Override examples

```bash
# Explicit flag (highest priority)
cartog --db /tmp/myproj.db index .
cartog --db /tmp/myproj.db search foo

# Environment variable
CARTOG_DB=~/.local/share/cartog/myproject.db cartog index .

# --db applies globally to all subcommands
cartog --db /tmp/x.db stats
cartog --db /tmp/x.db map
```

## Project identity (`[project]`)

A 9th top-level section. It is purely descriptive: nothing here changes how
the repo is indexed, walked, embedded, or queried.

```toml
[project]
name        = "billing-service"                                 # optional, <= 100 chars, defaults to the root dir name
description = "Invoice generation and payment reconciliation."  # optional, <= 280 chars, one line
```

| Key | Default | Notes |
|-----|---------|-------|
| `name` | project root's directory basename | Display name in `cartog projects list` and `cartog_list_projects`. |
| `description` | none (falls back to `README.md`) | One-line summary read by agents to route between projects. |

Both fields are optional, so a bare `[project]` header is valid and inert.

**Precedence** (each resolves independently, highest wins):

- **Name:** `[project] name` → project root's directory basename.
- **Description:** `[project] description` → first prose paragraph of
  `README.md` (also `README.markdown`, `README`), plain text, truncated to
  280 characters at a word boundary → none. A tagline in a blockquote counts as
  that paragraph; a blockquote that *leads with* a link or image, or that opens
  a `Note:`/`Warning:`/`Tip:`/`Important:`/`Caution:` callout, is skipped.

No env-var override for either field, a project's identity is not the kind
of per-machine knob the other sections' env vars exist for.

**Validation**, at config load (a violation rejects the config, with a
message naming the field and the limit):

- `name` over 100 characters, or `description` over 280 characters.
- Either field empty or whitespace-only.
- Either field containing a control character or a newline.

An unknown key inside `[project]` is salvaged like any other section: the
config still loads and the index still proceeds, but the description or name
it would have set is lost. See [unknown config keys](#cartog-warning-unknown-field-x-in-my-config)
in the troubleshooting guide.

This section is only read by config-aware writers (`cartog index`,
`cartog rag index`, `cartog pull`) to refresh the [project registry](../explanation/project-registry.md#step-3--self-populated-description);
`cartog serve` startup and the watcher leave the registry's stored name and
description untouched. A **rejected** config also leaves them untouched: its
`[project]` could not be read, so cartog keeps whatever a working config last
stored rather than replacing it with the README fallback. `cartog config` and `cartog doctor` also read it, see
[cli.md](cli.md#cartog-config) and [cli.md](cli.md#cartog-doctor).

## Cross-project MCP tools (`[mcp]`)

A 10th top-level section. It controls what `cartog serve` exposes; nothing here
changes how the repo is indexed or queried.

```toml
[mcp]
federated = true   # list and search other projects by symbol name (default: false)
```

| Key | Default | Notes |
|-----|---------|-------|
| `federated` | `false` | `true` exposes `cartog_list_projects` and `cartog_search_all` by symbol name. It gives no access to other projects' code. `false`, written explicitly, also overrides `CARTOG_MCP_FEDERATED`. |

Access to other projects' code (the `project` argument and `semantic: true`) comes from you, never
from a repository's file:

- `cartog serve --federated`
- the Claude Code plugin's `federated` option
- `CARTOG_MCP_FEDERATED` set to a true value, which the plugin option sets

A `.cartog.toml` also consents to indexing (see below). In a folder that holds several
repositories, use the plugin option or the flag instead, or cartog will index the whole folder.
The CLI's `cartog search --all` is unaffected, it is explicit per invocation.
An unknown key inside `[mcp]` is salvaged like any other section.
See [mcp-tools.md](mcp-tools.md#enabling-the-cross-project-tools).

## Index-creation consent gate

cartog will not create a `.cartog/` index for a project on its own. A fresh,
config-less repository stays untouched until you opt in. Consent is granted by
**any one** of:

1. a present `.cartog.toml` (run `cartog init` to scaffold one);
2. an existing index, once `.cartog/db.sqlite` (or the legacy `.cartog.db`)
   exists, the project is opted in and steady-state updates keep working, even
   with no config and no env var;
3. `CARTOG_AUTO_INIT` set to any non-empty value, indexes with in-memory
   defaults and **never writes a `.cartog.toml`**.

A broken (`Rejected`) `.cartog.toml` **is** still consent, the file's existence
is the opt-in, and whether its contents parse is a separate question. Reporting
`no .cartog.toml in this project` at someone looking straight at one is the
failure this avoids.

Rejection is wider than a syntax error: a credential-shaped `[remote]` key, an
`endpoint` carrying userinfo, an unknown `provider`, a malformed `[index]
exclude` glob, or an unreadable file all reject too. All of them grant consent, 
indexing reads none of those sections, and `push`/`pull` still refuse outright on
a rejected config, so the credential checks keep their teeth.

Settings still fail closed: every value falls back to its default and the reason
is printed. One exception protects you, creating a **new** index is refused,
because the unreadable config may have set `[database] path` and cartog will not
guess a location you configured away from. Fix the parse error, or pass
`--db <PATH>` to choose explicitly. An already-existing index re-indexes
normally, since its location is settled.

Behavior when none of the three hold:

| Surface | Behavior with no config and no index |
|---------|--------------------------------------|
| `cartog index` / `cartog rag index` / `cartog watch` | Refuse (non-zero) with a hint; no `.cartog/` created. |
| `cartog serve` / `cartog serve --watch` (the MCP plugin default) | Start **degraded**: no `.cartog/`, read tools return empty + a hint, the 2 write tools (`cartog_index`/`cartog_rag_index`) refuse, and `cartog_stats` reports the degraded state. With `--watch`, the watcher pre-builds the index the moment `cartog init` runs; the running server stays degraded until the client relaunches it. |
| Read commands (`search`, `map`, `refs`, …) and read MCP tools | Return empty results + a hint; no `.cartog/` created. |
| `cartog init` / `config` / `doctor` / `completions` / `manpage` / `self *` | Unchanged, never gated. |
| `cartog pull` / `push` | Not gated, invoking them **is** the opt-in (an explicit user action, like `cartog init`). `pull` materializes `.cartog/` because downloading a remote index is its whole job. |

The guarantee is that cartog never creates a `.cartog/` *on its own* (a
background hook, an MCP server, or a stray read). An explicit `cartog pull` you
typed is consent in itself, so it is allowed to create the index it fetches.

Installation and editor wiring (`cartog install` / `cartog ide`, the plugin's
MCP entry) are independent of this gate, they only touch the binary and MCP
config files, never the index.

### Linked git worktrees

A new index in a linked worktree (`git worktree add`) is copied from the main checkout's index, then
updated. This does not change consent: the worktree still needs its own `.cartog.toml` (a committed
one counts) or `CARTOG_AUTO_INIT`.

The copy happens when all of these hold:

| Condition | Detail |
|-----------|--------|
| Command | `index` or `rag index` without `--force`, `watch`, or `serve --watch` |
| Target | The worktree's default `.cartog/db.sqlite`, not yet created. No `--db`, `CARTOG_DB` or `[database] path` |
| Source | The main checkout has an index at the current schema version that shares at least one file |
| Redaction | With redaction on, the source was built with redaction |

`serve` without `--watch` does not copy. Edges are resolved again on the first pass that finds a
changed file. The first `index` also runs its LSP pass when no file changed. cartog prints `note: seeded from <path>` on stderr, `cartog index --json` reports
`seeded_from`, and MCP answers, `cartog_stats` and CLI reads (on stderr) warn until
the first pass ends. If the copy fails,
cartog logs a warning and indexes from scratch.

## Embedding provider configuration

For a task-oriented guide to switching providers, see [../how-to/switch-embedding-provider.md](../how-to/switch-embedding-provider.md).

Configure the embedding provider in `.cartog.toml`:

These options are mutually exclusive, use only one `[embedding]` section per `.cartog.toml`.

**Watcher auto-embed** (keep the local ONNX provider, control when embeddings run):

```toml
# omitted / unset → auto-detect: embed only if the repo already has embeddings
# auto_embed = true  → always auto-embed (even a never-indexed repo)
# auto_embed = false → never auto-embed
# Precedence: CARTOG_WATCH_RAG env > this key > --rag flag.
[embedding]
auto_embed = true
```

**Ollama provider:**

```toml
[embedding]
provider = "ollama"
model = "nomic-embed-text"

[embedding.ollama]
base_url = "http://localhost:11434"
```

**OpenAI-compatible `/v1/embeddings` endpoint** (OpenAI, Mistral, Voyage, Jina, OVHcloud, or a local server like Ollama /v1, LM Studio, vLLM):

```toml
[embedding]
provider = "openai"
model    = "text-embedding-3-small"

[embedding.openai]
base_url    = "https://api.openai.com/v1"  # or http://localhost:11434/v1 (Ollama), etc.
api_key_env = "OPENAI_API_KEY"             # env var NAME, not the key itself
```

**Concurrent embedding requests (ollama/openai):**

```toml
[embedding]
max_concurrent_requests = 4   # in-flight HTTP embed requests; 1..16, default 4
```

`max_concurrent_requests` caps how many embedding requests are in flight at once
for the network providers (the local ONNX provider ignores it, it parallelizes
via `[embedding.local] intra_threads`). Default **4**, clamped `1..=16`; `1` is
serial. `CARTOG_EMBED_CONCURRENCY` overrides it (env > TOML > default). It is a
transport setting, not part of the embedding fingerprint, so changing it never
forces a re-embed. Note: the fan-out is currently gated behind a live
batch-composition parity check; until that passes, both providers run serially
regardless of this value.

**Provider options:**

| Provider | Config | Setup | Notes |
|----------|--------|-------|-------|
| `local` (default) | No config needed | `cartog rag setup` to download models | ONNX Runtime via fastembed, ~230MB models |
| `ollama` | `provider = "ollama"` | Ollama server running with model pulled | No model download needed, dimension auto-detected. Compiled into every default build; **local ONNX stays the default provider**, set `provider = "ollama"` to use it. |
| `openai` | `provider = "openai"` | Reachable OpenAI-compatible `/v1` endpoint; API key in an env var (keyless for local servers) | One generic client for OpenAI, Mistral, Voyage, Jina, OVHcloud AI Endpoints, Together/Fireworks/DeepInfra, and local `/v1` servers (Ollama, LM Studio, vLLM), switch vendors by changing `base_url`. Dimension auto-detected. **API key read from the `api_key_env` env var, never stored in `.cartog.toml`**; unset → no auth header (keyless local). Compiled into every default build; opt in with `provider = "openai"`. Azure OpenAI is not supported (its `…/deployments/{id}/embeddings?api-version=…` path + `api-key:` header differ from the plain `/v1` + `Bearer` shape). |

**Default models (local provider):**

| Role | Config value | HuggingFace repo (downloaded) | Dim | Download size |
|------|-------------|-------------------------------|-----|---------------|
| Embedding | `BAAI/bge-small-en-v1.5` | `Qdrant/bge-small-en-v1.5-onnx-Q` (ONNX-quantized) | 384 | ~80MB |
| Reranker | `jinaai/jina-reranker-v1-turbo-en` (default) | `jinaai/jina-reranker-v1-turbo-en` | - | ~150MB |

Sizes above are **on-disk download size**, not resident memory. Loading a model
costs more than its weights (ONNX Runtime arenas scale with thread count), so
these figures are not a memory budget, set `[reranker] enabled = false` if you
need to avoid the cross-encoder's footprint entirely.

The embedding config value is the fastembed model code you set under `[embedding]
model`; cartog downloads the matching ONNX-quantized repo from HuggingFace into the
shared model cache (`$FASTEMBED_CACHE_DIR`, else `$XDG_CACHE_HOME/cartog/models`, else
`~/.cache/cartog/models`). English-only, non-English identifiers/comments get
degraded embeddings. Override the embedding model with any fastembed built-in via
`[embedding] model = "..."`.

An unknown `provider` value (embedding: `local`, `ollama`, `openai`; reranker: `local`, `none`) is rejected when `.cartog.toml` is loaded, with an error naming the bad value, a typo like `provider = "ollma"` fails fast instead of silently falling back to the default.

**Advanced local configuration:**

```toml
[embedding]
provider = "local"
model = "BAAI/bge-base-en-v1.5"    # any fastembed built-in model

[embedding.local]
query_prefix = "search_query: "     # for asymmetric models
document_prefix = "search_document: "
intra_threads = 4                   # cap ONNX CPU threads (default: all cores)
```

`intra_threads` **caps** the ONNX Runtime threads used while embedding
(`rag index`) and reranking. Default: **all cores** (fastembed's default); set
this to leave headroom on a busy machine (e.g. `intra_threads = 4`). The
`CARTOG_ONNX_THREADS` env var overrides it (e.g. `CARTOG_ONNX_THREADS=1`); env >
TOML > uncapped. Read at provider load, so restart `cartog serve` to change it.

**Reranker model**, the cross-encoder is configurable, mirroring `[embedding]
model`. The value is a fastembed reranker HuggingFace repo path; unset uses the
default (`jinaai/jina-reranker-v1-turbo-en`, ~150MB to download, small, fast,
and higher BEIR NDCG@10 than the older `bge-reranker-base`):

```toml
[reranker]
enabled  = true                                 # false = off, wins over `provider`
provider = "local"                              # "local" (default) | "none"
model    = "BAAI/bge-reranker-base"             # opt back to the former default (~1.1GB)
# model  = "jinaai/jina-reranker-v2-base-multilingual"  # multilingual (~300MB)
```

The reranker is not persisted, so switching models needs no re-index, the change
takes effect on the next search (a new model downloads once; a previously-used one
is reused from cache). Existing users who never pinned `model` are switched to the
new default automatically; pin `model = "BAAI/bge-reranker-base"` to keep the old
one (it reuses the already-downloaded weights). See
[troubleshooting](../troubleshooting.md) to reclaim the orphaned `bge-reranker-base`
cache.

**Disable re-ranking** (skips the ~150MB reranker download and its resident cost).
Either spelling works; `enabled = false` wins over an explicit `provider`:

```toml
[reranker]
enabled = false
# provider = "none"   # equivalent
```

Unknown keys inside a config section are reported on stderr with the valid
alternatives, so a typo like `rerank_mx = 10` is visible instead of silently
leaving you on defaults. The bad key is ignored and the rest of the config still
applies. (Unknown top-level *sections* warn the same way.)

## Hybrid search tuning (`[rag]`)

The `[rag]` section controls retrieval behaviour for `cartog rag search`. Defaults are tuned for the common case; override only when profiling reveals a bottleneck.

```toml
[rag]
retrieval_multiplier = 3   # over-retrieve N× results before fusion (default: 3)
retrieval_floor = 20       # minimum candidates to retrieve regardless of limit (default: 20)
rerank_max = 50            # max candidates sent to the cross-encoder reranker (default: 50)
rerank_min = 8             # skip reranker if fewer than this many candidates survive RRF (default: 8)
```

- `retrieval_multiplier`, both FTS5 and vector search retrieve `limit × retrieval_multiplier` candidates before Reciprocal Rank Fusion. Larger values improve recall at the cost of more reranker work.
- `retrieval_floor`, minimum number of candidates to retrieve, regardless of `limit`. Prevents degenerate behaviour on very small `--limit` values.
- `rerank_max`, caps the number of RRF-merged candidates forwarded to the cross-encoder. Lowering it speeds up reranking; raising it improves precision at the tail.
- `rerank_min`, if fewer than this many candidates survive RRF merge, the cross-encoder is skipped entirely. Avoids model overhead when the result set is already small.

## Remote storage (`[remote]`)

For a task-oriented guide to push/pull setup, see [../how-to/set-up-s3-sync.md](../how-to/set-up-s3-sync.md).

Opt in to sharing a pre-built index over an S3-compatible bucket by adding a `[remote]` section. This is **off by default**, no push or pull happens until the section is configured.

```toml
[remote]
url        = "s3://my-team-bucket/cartog/main"
# region   = "us-east-1"        # optional when endpoint is set
# endpoint = "https://minio.example.com"  # MinIO / Cloudflare R2 / floci
# path_style = true             # set true for most non-AWS endpoints
```

| Key | Default | Notes |
|-----|---------|-------|
| `url` | required | `s3://bucket/key` target. `--remote` on push/pull overrides it. |
| `region` | AWS-resolved | AWS region (e.g. `us-east-1`). Optional when `endpoint` is set. |
| `endpoint` | AWS S3 | Custom endpoint for S3-compatible stores. |
| `path_style` | `false` | Force path-style addressing. Set `true` for most non-AWS endpoints. |

**Credentials are never stored in `.cartog.toml`.** They are resolved exclusively from the standard AWS environment chain (env vars, `~/.aws` profile, or IMDS). Any credential-shaped key in `[remote]` (`access_key`, `secret_key`, `aws_*`, …) is rejected at parse time so a secret can't be committed by mistake.

Requires the binary to be built with the default `remote-s3` feature. `cartog doctor` verifies reachability.

## Secret redaction

cartog scrubs common secret patterns from indexed symbol text and skips
sensitive files. **On by default.** Disable with:

```toml
[security]
redact_secrets = false
```

- Redacts AWS keys, GitHub PATs, Slack/Stripe tokens, JWTs, and quoted
  `password`/`secret`/`token`/`api_key` assignments, replacing them with
  `[REDACTED_SECRET]` in stored content, signatures, docstrings, and embeddings.
  Best-effort: not every secret is caught (see
  [../explanation/architecture.md](../explanation/architecture.md#secret-redaction)).
- Always excludes sensitive files (`.env`, `*.pem`, `id_rsa`,
  `credentials.json`, ...) from indexing, regardless of `redact_secrets`.
- Toggling `redact_secrets` triggers a one-time full re-index so already-stored
  content is scrubbed (or restored); a notice is printed.

## Index exclude globs

For `.gitignore` interaction and the built-in prune list, see [`.gitignore` awareness](#gitignore-awareness) below.

cartog already prunes common dependency and build directories (`node_modules`,
`target`, `vendor`, `dist`, `build`, `.dart_tool`, dot-directories, ...). To skip
additional paths, vendored or generated trees under non-standard names that the
built-in list misses, add repo-root-relative globs:

```toml
[index]
exclude = ["vendor/**", "third_party/**", "**/*.generated.*"]
```

- Globs are repo-root-relative and match both files and directories. A matched
  **directory is pruned** (never descended into), so excluding a large vendored
  tree also saves the walk cost.
- `dir/**` excludes everything under `dir` and prunes `dir` itself; `**/*.ext`
  excludes files by extension anywhere in the tree.
- `*` and `?` are **segment-local** (they don't cross `/`), like `.gitignore`.
  `src/*` matches every direct entry of `src`, including subdirectories, which
  are then pruned, so it effectively excludes the whole of `src` (same as
  `.gitignore`). To exclude only files at one level, use a suffix glob like
  `src/*.rs`; to exclude a whole subtree explicitly, use `src/**`.
- A malformed or empty glob is rejected when the config loads, not at first index.
- The same globs are honored by `cartog watch` / `serve --watch`, so the live
  index and a manual `cartog index` always agree on scope.
- This is a cartog-specific filter applied on top of `.gitignore` and the
  built-in prune list (see below).

Run `cartog index --force <path>` after changing `exclude` so paths that are now
excluded are removed from an existing index.

## Parse parallelism

The parse phase runs across a rayon worker pool. Cap it for low-CPU or
memory-constrained hosts (e.g. shared CI):

```toml
[index]
jobs = 4
```

- Absent or `0` = auto (`available_parallelism`, i.e. CPU count); any value is
  clamped to `1..=64`. (`0` means auto, not serial, use `1` for single-threaded.)
- Precedence: `cartog index --jobs N` flag > `CARTOG_JOBS` env > this key.
- The parse phase runs inside a dedicated pool sized to this value, so the cap
  applies on **every** index, including under a long-lived `cartog serve` /
  `serve --watch`. The `--jobs` flag is per-invocation (the `index` command);
  for daemons set the env var or this key.

## `.gitignore` awareness

cartog honors `.gitignore` (and `.git/info/exclude`) by default, including
**nested** `.gitignore` files in subdirectories, so vendored or generated trees
that git already ignores (`node_modules`, a CocoaPods `Pods/`, build output, …)
are skipped without any cartog config. `.gitignore` is applied even when the
tree has no `.git` directory.

- A `.cartogignore` file (same syntax as `.gitignore`, including negation and
  nested files) adds cartog-specific ignores and is always honored.
- The built-in prune list (`node_modules`, `target`, `vendor`, `dist`, `build`,
  `.dart_tool`, dot-directories, …) and `[index] exclude` apply **on top**, 
  they prune even paths that `.gitignore` would have kept (e.g. a repo that
  `!`-unignores `node_modules`).
- To index files git ignores (e.g. committed generated code), opt out:

```toml
[index]
respect_gitignore = false
```

  The built-in prune list and `[index] exclude` still apply with the opt-out on.

## LSP server overrides

For a task-oriented guide, see [../how-to/configure-lsp-servers.md](../how-to/configure-lsp-servers.md).

By default cartog resolves a language's LSP server from `PATH` (e.g.
`rust-analyzer`, `gopls`). `[lsp.<lang>]` overrides that with an explicit
command, most usefully a Dockerized server, so cartog can resolve edges on a
host without the language's native toolchain installed:

```toml
[lsp.dart]
command = ["docker", "run", "--rm", "-i",
           "-v", "${ROOT}:${ROOT}", "-w", "${ROOT}", "cartog-lsp-dart:stable"]
```

- `command` is the full argv; `command[0]` is the executable (looked up on
  `PATH` or given as an absolute path), the rest are its arguments.
- `${ROOT}` in any element expands to the indexed project root (host-absolute).
- **Path mirroring is required.** cartog talks to the server over stdio using
  `file://` URIs built from the host path. A container must therefore see the
  repo at the *same* path, hence `-v ${ROOT}:${ROOT} -w ${ROOT}`. A container
  path that differs from the host path will make every definition resolve as
  "external" and is unsupported.
- The override only applies to the keyed cartog language (`dart`, `go`,
  `python`, ...); it must be a language cartog already supports.
- The server's stderr is logged to `${TMPDIR}/cartog-lsp/<language>.log`.
- cartog sends `processId: null` in the LSP `initialize` for an override server
  (a native server gets cartog's real PID). A container runs in its own PID
  namespace where cartog's host PID does not exist, so a real `processId` would
  trip the LSP parent-liveness check and make some servers (notably pyright and
  typescript-language-server) exit at startup. Handled automatically, no config
  needed. The override server is still reaped when cartog exits normally.

Run `cartog index --force <path>` after adding an override; the server is
spawned during the LSP edge-resolution pass.

## Concurrent LSP servers

```toml
[lsp]
max_concurrent_servers = 2
```

- Absent or `0` = auto (`min(languages_in_pass, 4)`). `CARTOG_LSP_MAX_SERVERS`
  overrides (env > TOML); `1` forces serial.
- Each server is RAM-heavy (rust-analyzer ~1-2GB resident). Lower the cap on a
  constrained host; most repos have fewer than 4 LSP languages so the cap rarely
  binds.
- Applies to `cartog index` with no live `cartog serve` peer (a bare index). When
  a serve peer holds the DB, the index defers its LSP pass to that warm peer,
  which resolves serially. Resolution output is byte-identical regardless of cap.

## Compile-time feature flags

```bash
cargo install cartog                                    # default: LSP + S3 sync + Ollama + OpenAI providers (local ONNX is the runtime default)
cargo install cartog --no-default-features              # minimal: drops LSP, S3 sync, Ollama, and OpenAI
cargo install cartog --no-default-features --features lsp  # selective: LSP only
```

## Environment variables

Runtime overrides (per-machine / per-invocation), in addition to `.cartog.toml`:

| Variable | Default | Effect |
|----------|---------|--------|
| `CARTOG_DB` | auto-detect | Database path (same as `--db`). |
| `CARTOG_MCP_FEDERATED` | unset | `1`/`true` gives `cartog serve` full cross-project access, like `--federated`, unless the config says `[mcp] federated = false`. The Claude Code plugin sets it from its `federated` option. |
| `CARTOG_AUTO_INIT` | unset | Opt a config-less project into indexing. Set to any non-empty value to let `cartog index` / `rag index` / `watch` (and the MCP write tools + watcher) create a `.cartog/` with in-memory defaults: **no `.cartog.toml` is written**. Unset and with no `.cartog.toml` and no existing index, those write paths refuse and `cartog serve` starts degraded (see [the consent gate](#index-creation-consent-gate)). |
| `CARTOG_JOBS` | CPU count | Parse worker pool size for `cartog index` (clamped `1..=64`). Overrides `[index] jobs`; the `--jobs` flag overrides it. |
| `CARTOG_LSP_MAX_SERVERS` | `min(langs, 4)` | Max concurrent LSP servers in the indexer's edge pass. Overrides `[lsp] max_concurrent_servers`; `1` forces serial. |
| `CARTOG_ONNX_THREADS` | all cores | Caps ONNX CPU threads for `rag index` + reranking. Overrides `[embedding.local] intra_threads`. `1` forces single-core. |
| `CARTOG_EMBED_CONCURRENCY` | `4` | In-flight HTTP embed requests for ollama/openai (clamped `1..=16`). Overrides `[embedding] max_concurrent_requests`. Ignored for local. |
| `CARTOG_WATCH_RAG` | unset | Force watcher auto-embed; overrides `[embedding] auto_embed` and `--rag`:<br>`1` = force on<br>`0` = force off<br>unset = auto-detect from the DB |
| `CARTOG_SINGLE_WRITER` | `1` | `0` disables MCP single-writer election (every `cartog serve` opens read-write). |
| `CARTOG_REGISTRY` | `<state_dir>/projects.sqlite` | Path to the machine-local project registry read by `cartog projects`. Must be **absolute**, a relative value is refused (it would give each directory its own registry). Set to an **empty** value to disable the registry entirely: both reads and writes become no-ops. `cartog doctor` prints the resolved path, or names which of the three causes disabled it. |
| `CARTOG_MCP_MAX_BYTES` | `65536` | Max bytes per MCP tool response before truncation. |
| `CARTOG_MCP_COMPACT` | `1` (on) | MCP tools strip heavy fields by default (symbol cache hashes + docstrings; `cartog_rag_search`/`cartog_trace` bodies bounded to a ~500-byte snippet; `cartog_context` keeps budgeted bodies). Set `0`/`false`/`no`/`off` to return full bodies. |
| `CARTOG_NO_UPDATE_CHECK` | unset | Set to skip the background self-update check, and to silence every drift notice: the plugin's SessionStart notice, `doctor`'s version row, and the MCP server's drift sentence and `cartog_stats` pin fields. An explicit `cartog_update` still arms the plugin's pinned version. |
| `CARTOG_UPDATE_CHECK` | unset | Force an update check regardless of cadence. |
| `CARTOG_GITHUB_API_URL` | GitHub releases API | Override the GitHub API endpoint used for update checks. Useful in air-gapped environments or integration tests. |
| `CARTOG_PLUGIN_JSON` | unset | Explicit path to the plugin manifest file, used by the MCP server to discover a deferred-update pin. Falls back to `<CLAUDE_PLUGIN_ROOT>/.claude-plugin/plugin.json`, where `CLAUDE_PLUGIN_ROOT` is forwarded to the server process via `plugin.json`'s `mcpServers.cartog.env`. |
| `CARTOG_PROGRESS` | unset | Non-interactive runs (scripts, CI, captured output) are silent by default. Set to any value (e.g. `1`) for a plain line on each phase change and every 5 s while a phase runs, with the current counters (a phase shorter than the 200 ms poll can go unprinted), on stderr. Applies to `cartog index`, `rag setup` and `rag index`. A TTY always gets the animated spinner. The Claude Code plugin's SessionStart hook sets it on every `index` and `rag index` it runs:<br>• foreground `index`: heartbeat on the hook's stderr<br>• background `index` (first install) and `rag index`: heartbeat in the project's `session-<project>-<hash>.log` (see `CARTOG_LOG_DIR`) |
| `CARTOG_LOG_DIR` | `~/.cache/cartog` | Directory for the `last-update` breadcrumb written after a self-update, and for the plugin hook's files:<br>• `session-<project>-<hash>.log` and `last-error-<project>-<hash>`, one pair per project<br>• `last-error` for self-update failures, which concern the whole machine<br>• `session.log` for the SessionEnd self-update hook<br>Respects `$XDG_CACHE_HOME` when set. |
| `CARTOG_LSP_READY_TIMEOUT_SECS` | `20` | Seconds to wait for an LSP server to finish loading its project model before the first definition request. |
