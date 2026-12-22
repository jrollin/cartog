# MCP setup (per-editor wiring)

This page documents the config files cartog writes for each supported MCP client. Use it when you want to edit by hand instead of running `cartog ide`.

> **Auto-setup**: `cartog ide` writes these files for you and handles scope (project vs user) and idempotent merging; `cartog uninstall` takes the `cartog` entry out again. See [usage.md, `cartog ide`](usage.md#per-editor-wiring-cartog-ide) for the auto-setup CLI.

All clients need `cartog` on your `PATH` first:

```bash
# Recommended — no Rust required
curl -fsSL https://www.cartog.dev/install.sh | sh

# Cargo (Rust 1.90+ required)
cargo install cartog             # latest version
cargo install cartog@<version>   # specific version (see Releases)
```

## Claude Code

Claude Code reads MCP servers from two places. `cartog ide --client claude-code` writes both (project + user scope). To write only the project file by hand, use the snippet below.

Project-scoped, committable, recommended (`<repo>/.mcp.json`):

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve", "--watch"]
    }
  }
}
```

User-scoped, applies to every repo on your machine (`~/.claude/settings.json`):

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve", "--watch"]
    }
  }
}
```

Or use the Claude CLI directly:

```bash
claude mcp add cartog -- cartog serve --watch              # user scope
claude mcp add --scope project cartog -- cartog serve --watch
```

Cross-project access is off by default. Add `"--federated"` to `args` to let the agent read other
indexed projects. The Claude Code plugin has a `federated` option instead. See
[how-to/query-another-project.md](how-to/query-another-project.md).

Under `--watch`, embeddings auto-refresh on file change when the repo already
has embeddings (run `cartog rag index` once to opt in), no `--rag` needed. Add
`"--rag"` to `args` only to force embedding on a repo that has never been
indexed.

> **`--watch` for every client.** `cartog ide`/`install` registers
> `["serve", "--watch"]` for all editors. The single-writer election makes
> concurrent watchers safe: the first `cartog serve` instance owns the watcher,
> the rest attach read-only and ride its updates over WAL, no lock contention,
> no double-indexing. Drop the watcher with `cartog ide --no-watch`, or call
> `cartog index` manually when you prefer a manual refresh.

## Claude Desktop

Edit `~/Library/Application Support/Claude/claude_desktop_config.json` (macOS) or `%APPDATA%\Claude\claude_desktop_config.json` (Windows):

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

Restart Claude Desktop after editing.

## Cursor

Open Settings > MCP Servers > Add Server:

- **Name**: `cartog`
- **Type**: `command`
- **Command**: `cartog serve`

Or edit `.cursor/mcp.json` in your project root, or `~/.cursor/mcp.json` to
enable cartog in every project:

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

## Windsurf

Edit `~/.codeium/windsurf/mcp_config.json`:

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

## OpenCode

Edit `~/.config/opencode/opencode.json` (or your project's `opencode.json`):

```json
{
  "mcp": {
    "cartog": {
      "type": "local",
      "command": ["cartog", "serve"],
      "enabled": true
    }
  }
}
```

`cartog ide` rewrites only `type` and `command` on an existing entry, so
`enabled`, `environment` and `timeout` stay.

## Zed

Edit `~/.config/zed/settings.json`:

```json
{
  "context_servers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

## Codex CLI

Edit `~/.codex/config.toml` (Codex reads MCP servers only from this user-global
file, there is no per-project Codex config):

```toml
[mcp_servers.cartog]
command = "cartog"
args = ["serve"]
```

If you use Codex on multiple cartog projects, name each section uniquely
(e.g. `[mcp_servers.cartog-myproj-1a2b3c4d]`) so they coexist. `cartog ide`
does this automatically: section name is `cartog-<slug>-<hash8>`, where
`<slug>` is the project directory name (lowercased, non-alphanumerics → `-`)
and `<hash8>` is the first 4 bytes of SHA-256 of the absolute project path.

## Gemini CLI

Edit `~/.gemini/settings.json`:

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

## VS Code (GitHub Copilot)

Two scopes, `cartog ide` (or `cartog install vscode`) writes both:

- **Project**: `.vscode/mcp.json` in your repo root (per-workspace).
- **User** (every workspace): `Code/User/mcp.json` under the VS Code config dir, 
  `~/Library/Application Support/Code/User/mcp.json` (macOS),
  `~/.config/Code/User/mcp.json` (Linux), `%APPDATA%\Code\User\mcp.json` (Windows).

Note that VS Code's top-level key is `servers` (no `Mcp` prefix):

```json
{
  "servers": {
    "cartog": {
      "type": "stdio",
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

If VS Code is launched from Finder/Dock (not a terminal), it may not have your
shell `PATH`, so a bare `"command": "cartog"` can fail to spawn. Use the absolute
path (e.g. `"command": "/Users/you/.local/bin/cartog"`) if the server won't start.

## Antigravity

Edit `~/.gemini/config/mcp_config.json` (user-global, shared by Antigravity 2.0,
IDE and CLI; no per-project config):

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

## Kiro

Edit `.kiro/settings/mcp.json` in your project root (workspace scope, takes
precedence) or `~/.kiro/settings/mcp.json` (user scope):

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

## Hermes Agent

Edit `~/.hermes/config.yaml` (Hermes reads MCP servers from this user-global
YAML file under the `mcp_servers` key):

```yaml
mcp_servers:
  cartog:
    command: cartog
    args:
      - serve
```

`cartog ide` upserts only the `cartog` entry, leaving your other servers and
top-level keys intact. You can also use Hermes' own `hermes mcp add` CLI.

## GitHub Copilot CLI

Edit `~/.copilot/mcp-config.json` (user-global; Copilot CLI's project file is
the `.mcp.json` that the Claude Code section writes), or run
`cartog ide --client copilot-cli`. With `COPILOT_HOME` set, the file is
`$COPILOT_HOME/mcp-config.json`:

```json
{
  "mcpServers": {
    "cartog": {
      "type": "local",
      "command": "cartog",
      "args": ["serve"],
      "tools": ["*"]
    }
  }
}
```

## Qwen Code

Edit `.qwen/settings.json` in your project root, or `~/.qwen/settings.json`
(user scope):

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"]
    }
  }
}
```

## Cline

The VS Code extension and the Cline CLI keep separate files:

| Client | `cartog ide --client` | File |
|---|---|---|
| Cline (VS Code extension) | `cline` | `<VS Code user dir>/globalStorage/saoudrizwan.claude-dev/settings/cline_mcp_settings.json` |
| Cline CLI | `cline-cli` | `~/.cline/data/settings/cline_mcp_settings.json` (or `$CLINE_MCP_SETTINGS_PATH`) |

`<VS Code user dir>` is `~/Library/Application Support/Code/User` on macOS,
`~/.config/Code/User` on Linux and `%APPDATA%\Code\User` on Windows.

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"],
      "disabled": false
    }
  }
}
```

`cartog ide` rewrites only `command` and `args` on an existing entry, so the
`disabled` toggle and tool approvals (`autoApprove`) you set in Cline stay.
It skips the extension file when VS Code's user dir does not exist. For Cline
running inside Cursor or Windsurf, add the entry from Cline's MCP settings.

## Roo Code

Edit `.roo/mcp.json` in your project root, or the extension's global file
`<VS Code user dir>/globalStorage/rooveterinaryinc.roo-cline/settings/mcp_settings.json`
(same `<VS Code user dir>` as Cline):

```json
{
  "mcpServers": {
    "cartog": {
      "command": "cartog",
      "args": ["serve"],
      "disabled": false
    }
  }
}
```

As with Cline, `cartog ide` keeps `disabled` and `alwaysAllow` on an existing entry.

## Kilo Code

Kilo's extension and CLI share one config: `.kilo/kilo.jsonc` (or
`.kilo/kilo.json`) in your project root, or `~/.config/kilo/kilo.jsonc` (or
`kilo.json`) for every project. MCP servers live under the `mcp` key:

```json
{
  "mcp": {
    "cartog": {
      "type": "local",
      "command": ["cartog", "serve"],
      "enabled": true
    }
  }
}
```

`cartog ide` edits an existing `kilo.jsonc` when it holds plain JSON. A
`kilo.jsonc` with comments or trailing commas is left untouched and reported as
skipped: add the entry by hand. At user scope, an existing `config.json` is
also accepted. On an existing entry, only `type` and `command` are rewritten,
so `enabled`, `environment` and `timeout` stay.

## Any other MCP-compatible client

The config pattern is always the same, point the client at `cartog serve` over stdio:

- **Command**: `cartog`
- **Args**: `["serve"]`
- **Transport**: stdio (default)

## See also

- [usage.md (`cartog ide`)](usage.md): auto-setup CLI (writes these files for you)
- [mcp-tools.md (Available tools)](reference/mcp-tools.md#available-tools): what each `cartog_*` tool returns
- [editor-integration.md](editor-integration.md), non-MCP integration (CLI shell-out, quickfix, picker) for Neovim, Emacs, etc.
