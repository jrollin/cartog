# How to Query Another Project on This Machine

> For the command reference see [../reference/cli.md](../reference/cli.md#cartog-projects-listaddscanforgetprune).
> For the MCP side see [../reference/mcp-tools.md](../reference/mcp-tools.md#querying-another-project-project).
> For why the registry stores metadata rather than merging graphs see
> [../explanation/project-registry.md](../explanation/project-registry.md).

cartog indexes one project per database. You do not need a merged index to ask about a second
repository: an agent passes `project` to a read tool, and a shell command passes `--db`.

## Work from a folder of repositories

The case: your agent session starts in `~/work`, which holds `billing`, `orders` and
`api-gateway`. `~/work` is not a git repository itself. cartog calls this a workspace folder.

### 1. Index each repository

```bash
cd ~/work/billing && cartog init && cartog index --rag
cd ~/work/orders && cartog init && cartog index --rag
```

`--rag` also builds the embeddings used by semantic search. Drop it for keyword search only.

Do not run `cartog init` or `cartog index` in `~/work`. That would put every repository into one
graph. cartog does not advise it there: it lists the indexed projects and how to reach them. With
cartog 0.39.0 or later, the Claude Code plugin also tells the agent at session start how many there
are and how to query them. `cartog projects list` names them.

### 2. Turn on cross-project access

It is off by default, because it lets a session read other repositories' code, paths and
README text.

| Client | How | Access |
|--------|-----|--------|
| Claude Code plugin | Set the plugin option `federated` ("Cross-project tools") in `/plugin`, or at install: `claude plugin install cartog@cartog-plugins --config federated=true` | Full |
| Any MCP client | Start the server with `cartog serve --federated` | Full |
| One project | Add `[mcp] federated = true` to its `.cartog.toml` | Names only: list projects and search symbol names (no signatures or docstrings) |

Step 3, and in step 4 the semantic search and the `project` argument, need full access.

Restart the client so it reads the tool list again.

Do not add a `.cartog.toml` to the workspace folder only to set this. The file also consents to
indexing, so cartog would index the whole folder. Use the plugin option or the flag there.

### 3. Query a project

Pass `project` to any read tool. No `cd`, no `--db`:

```text
cartog_search   { "query": "CreateOrder", "project": "orders" }
cartog_outline  { "file": "internal/order/order.go", "project": "~/work/orders" }
cartog_impact   { "name": "CreateOrder", "project": "orders" }
```

`project` accepts a project name, a path to any file or folder inside it, or a `db_path` or `id`
from `cartog_list_projects`. The answer starts with a `Project ...` line. File paths in the answer
are relative to that project's root, so keep passing the same `project`.

### 4. Search when you do not know the project

```text
cartog_search_all { "query": "CreateOrder" }
cartog_search_all { "query": "retry a failed payment", "semantic": true }
```

Then ask who uses what you found, in that project. Pass its `db_path` from the result: two indexes
can share a root.

```text
cartog_refs { "name": "CreateOrder", "project": "~/work/orders/.cartog/db.sqlite" }
```

With names-only access, ask in a shell instead:

```bash
cartog refs CreateOrder --db ~/work/orders/.cartog/db.sqlite
```

The first search matches symbol names. The second searches by meaning, see
[semantic search across projects](#search-by-meaning).

### 5. Keep the indexes fresh

A foreign project is read as it was last indexed. `cartog_changes` there leaves out unstaged edits. cartog never re-indexes it from your session.
The `Project ...` line says how many days ago that was. To refresh:

```bash
cd ~/work/orders && cartog index --rag
```

## Query from a shell

```bash
cartog projects list                                   # 1. find the other project
cartog search CreateOrder --db ~/work/orders/.cartog/db.sqlite   # 2. query it
```

Every command that accepts `--db` works this way: `search`, `outline`, `refs`, `callees`,
`impact`, `hierarchy`, `deps`, `trace`, `context`, `map`, `stats`, `rag search`.

For scripts, `--json` gives a stable shape:

```bash
DB=$(cartog projects list --json | jq -r '.projects[] | select(.name=="orders").db_path')
cartog impact CreateOrder --db "$DB"
```

## Search every project at once

```bash
cartog search CreateOrder --all                           # every eligible project
cartog search Invoice --all --under ~/work                # only that subtree
cartog search Invoice --all --under ~/work --lang ruby    # and only Ruby projects
```

Results are grouped per project and ranked within each one. `--limit` applies per project. Every
eligible project is queried. `--max-projects N` caps that, and the output names what it skipped.
The current project is not included: a plain `cartog search` covers it. See
[`cartog search --all`](../reference/cli.md#searching-the-machines-other-projects---all).

### Search by meaning

```bash
cartog rag search "retry a failed payment" --all --under ~/work
```

- Every eligible project is searched. The 10 best are shown, the others are named.
- Results are grouped per project, 3 per project by default (`--limit`), with a short snippet.
- Projects are ordered by closest vector match, keyword-only ones last. This is a heuristic, not a
  ranking.
- A project with no embeddings, or with another embedding model, is matched by keyword only.
- The re-ranker is not used.

## When a project is not listed

Every `cartog index`, `cartog rag index`, `cartog pull`, watcher re-index and `cartog serve`
startup records its project. A project indexed a while ago and not touched since may be missing:

```bash
cartog projects add ~/work/orders      # register one existing index
cartog projects scan ~/work --dry-run  # see what a scan would register
cartog projects scan ~/work            # register every indexed project under ~/work
```

Neither re-indexes. The project shows `never` for last-indexed until its next `cartog index`.
`add` refuses a path with no index. `scan` walks only the folder you name (`--depth`, default 2).

## Reading the markers

```text
billing    8134 symbols   412 files  rust, markdown    2h ago  [live]
  /home/u/work/billing/.cartog/db.sqlite
orders     2201 symbols    98 files  go                3d ago  [stale-schema v6]
  /home/u/work/orders/.cartog/db.sqlite
old-thing     ? symbols      ? files  —                never   [missing]
  /home/u/work/old-thing/.cartog/db.sqlite
```

| Marker | What to do |
|--------|-----------|
| `live` | A `cartog serve`/`watch` peer holds it. Reading it is still fine. |
| `stale-schema vN` | Written by an older cartog. Run `cartog index` there before querying it. |
| `missing` | The database is gone. `cartog projects prune` drops the row. |
| `embed-mismatch` | Its embeddings use another model, so semantic queries on it are keyword-only. To align, set the same `[embedding]` settings and run `cartog rag index` there. |

A `?` count means "not known", not zero.

## Give your project a description

Agents route on the description. Add one line to `.cartog.toml`:

```toml
[project]
name        = "orders"
description = "Order creation, tracking, and fulfilment."
```

Without it, cartog uses the first prose paragraph of `README.md`, truncated to 280 characters.
A tagline in a blockquote counts. A blockquote that starts with a link, an image, `Note:` or
`Warning:` is skipped. The next `cartog index` picks the change up, even with no code change.
`cartog doctor` flags a project with no description (advisory). See
[config.md § Project identity](../reference/config.md#project-identity-project).

## Housekeeping

```bash
cartog projects prune --dry-run   # what would be dropped
cartog projects prune             # drop rows whose database is gone
cartog projects forget <target>   # drop one row; the index is untouched
```

`forget` accepts a project id, root path, database path, or name. An ambiguous name drops nothing
and prints the candidate ids. A later `cartog index` registers the project again.

## Turning the registry off

```bash
export CARTOG_REGISTRY=            # empty: disables reads and writes
export CARTOG_REGISTRY=/shared/projects.sqlite   # or relocate it (absolute paths only)
```

With it disabled, `cartog projects list` says there is no registry, and `project` cannot resolve.

## What this does not do

- No cross-project edges. A call from one repository into another is not an edge.
- No merged ranking. Results stay grouped per project.
- No writes. Another project's index is opened read-only.
- No description for a project that has neither `[project] description` nor a README paragraph.
