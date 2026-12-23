#!/usr/bin/env bash
set -euo pipefail

# SessionStart hook: ensure cartog index is current without blocking the TUI.
#
# Foreground (sub-second when binary is present):
#   F1. Surface any error from the previous session's background pipeline.
#   F2. If binary is MISSING, fork install + first-index + RAG into the
#       background subshell and exit 0 fast. MCP won't have cartog this
#       session — it will pick up next session. /cartog-install repairs
#       on demand.
#   F2a. Without consent to index: name the indexed projects under a workspace
#       folder, or hint at `cartog init` on a TTY, then exit 0.
#   F3. Drift warning if the installed binary doesn't match plugin.json
#       (model-facing; the user-visible notice is drift_notice.sh, a sibling
#       SessionStart command).
#   F4. `cartog index .` (incremental, typically <1s for unchanged trees).
#
# Background (forked into one subshell, logged to the project's
# ~/.cache/cartog/session-<project>-<hash>.log):
#   B0. Deferred update: arm the plugin pin when drifted and not yet armed
#       (converges even if SessionEnd never runs), else apply an armed intent.
#   B1. cartog rag setup — download cross-encoder reranker (~150MB, first time).
#   B2. cartog rag index . — embed symbols for vector search.
#
# Failures during the background pipeline (or, separately, the foreground
# index) are written to the project's ~/.cache/cartog/last-error-<project>-<hash>
# and surfaced on the next SessionStart in that project; a later successful
# pipeline clears it. Self-update failures are machine-wide: they go to
# ~/.cache/cartog/last-error and surface in whichever project starts next.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]:-$0}")" 2>/dev/null && pwd)" || SCRIPT_DIR="."
LOCK_DIR="${CARTOG_LOCK_DIR:-/tmp/cartog-rag-index.lock}"

# GIT_ROOT is needed for both the DB resolver below and the no-toml gate
# in the foreground flow, so resolve it once up front, independent of
# CARTOG_DB. (Setting CARTOG_DB used to bypass the resolver branch and
# leave GIT_ROOT unset, causing the gate to miss a git-root .cartog.toml
# when run from a subdirectory.)
GIT_ROOT="$(git rev-parse --show-toplevel 2>/dev/null)" || true
# Keys the per-project session log and last-error file below.
PROJECT_ROOT="${GIT_ROOT:-$PWD}"

# Resolve the database path using the same priority as the Rust binary:
#   1. CARTOG_DB env var (explicit override)
#   2. .cartog.toml database.path (local project config)
#   3. Git root: prefer .cartog/db.sqlite, fall back to legacy .cartog.db
#   4. cwd fallback (.cartog/db.sqlite, or legacy .cartog.db if present)
if [ -n "${CARTOG_DB:-}" ]; then
    DB_FILE="$CARTOG_DB"
else
    TOML_DB=""
    for _dir in "." "$GIT_ROOT"; do
        [ -n "$_dir" ] && [ -f "$_dir/.cartog.toml" ] && {
            TOML_DB="$(sed -n '/^\[database\]/,/^\[/{s/^path[[:space:]]*=[[:space:]]*"\(.*\)"/\1/p;}' "$_dir/.cartog.toml" 2>/dev/null)" || true
            [ -n "$TOML_DB" ] && break
        }
    done
    if [ -n "$TOML_DB" ]; then
        case "$TOML_DB" in
            "~/"*) DB_FILE="${HOME}${TOML_DB#\~}" ;;
            *)     DB_FILE="$TOML_DB" ;;
        esac
    else
        _root="${GIT_ROOT:-.}"
        if [ -f "${_root}/.cartog/db.sqlite" ]; then
            DB_FILE="${_root}/.cartog/db.sqlite"
        elif [ -f "${_root}/.cartog.db" ]; then
            DB_FILE="${_root}/.cartog.db"
        else
            DB_FILE="${_root}/.cartog/db.sqlite"
        fi
    fi
fi

# Plugin tag is kept in sync with the binary version at release time.
PLUGIN_JSON="${CARTOG_PLUGIN_JSON:-${SCRIPT_DIR}/../../../.claude-plugin/plugin.json}"
PLUGIN_VERSION="$( { sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$PLUGIN_JSON" 2>/dev/null || true; } | head -n 1)"

SESSION_LOG_DIR="${CARTOG_LOG_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/cartog}"
if ! mkdir -p "$SESSION_LOG_DIR" 2>/dev/null; then
    SESSION_LOG_DIR="/tmp"
fi
# One log and one error file per project: a failure surfaces in the project
# it came from, and the log holds only that project's runs (LOCK_DIR already
# keeps background pipelines of different projects from overlapping).
# 64 bytes keeps "session-<name>-<hash>.log" under the 255-byte file name limit.
_project_name="$(basename "$PROJECT_ROOT" | tr -c 'A-Za-z0-9._\n-' '_' | cut -c1-64)"
_project_hash="$(printf '%s' "$PROJECT_ROOT" | cksum | cut -d ' ' -f 1)"
PROJECT_KEY="${_project_name:-root}-${_project_hash}"
SESSION_LOG="$SESSION_LOG_DIR/session-$PROJECT_KEY.log"
PROJECT_ERROR_FILE="$SESSION_LOG_DIR/last-error-$PROJECT_KEY"
# Machine-wide (self-update) errors, plus files left by older plugin versions.
LAST_ERROR_FILE="$SESSION_LOG_DIR/last-error"
# printf-style; prefixes the project line the F1 banner reads back.
write_last_error() {
    # shellcheck disable=SC2059
    { printf 'project: %s\n' "$PROJECT_ROOT"; printf "$@"; } > "$PROJECT_ERROR_FILE"
}
# Touch a marker before a pipeline runs; pass it to clear_stale_project_error.
new_pipeline_marker() {
    mktemp "${TMPDIR:-/tmp}/cartog-pipeline.XXXXXX" 2>/dev/null || true
}
# After a successful run: clear the project error only if it predates the
# run's marker, so a concurrent session's later failure keeps its banner.
clear_stale_project_error() {
    [ -n "$1" ] || return 0
    if [ "$PROJECT_ERROR_FILE" -ot "$1" ]; then
        rm -f "$PROJECT_ERROR_FILE" 2>/dev/null || true
    fi
}
# printf-style, no project line: a self-update failure is machine-wide.
write_machine_error() {
    # shellcheck disable=SC2059
    printf "$@" > "$LAST_ERROR_FILE"
}
# Breadcrumb written by `cartog self update --apply-pending` on a successful
# boundary swap; surfaced once here to confirm the deferred update landed.
LAST_UPDATE_FILE="$SESSION_LOG_DIR/last-update"
# Leftover marker = a SessionEnd swap was SIGKILL'd mid-flight. The intent is
# persisted and retries, so it's a heads-up, not an error.
APPLY_MARKER_FILE="$SESSION_LOG_DIR/apply-in-progress"

# F1: surface any error from the previous session's background pipeline.
# stdout (not stderr): SessionStart stdout reaches the user via the model's
# context; stderr is discarded when the hook exits 0.
# Reads this project's file, then the machine-wide one. Line 1 "project: <root>"
# names the failing project; a self-update failure has none. A machine-wide file
# from an older plugin may name another project.
for _err_file in "$PROJECT_ERROR_FILE" "$LAST_ERROR_FILE"; do
    [ -f "$_err_file" ] || continue
    # One read: another session may rewrite the file between two.
    _err_record="$(cat "$_err_file" 2>/dev/null)" || _err_record=""
    rm -f "$_err_file" || true
    _err_first="${_err_record%%$'\n'*}"
    _err_project="${_err_first#project: }"
    if [ "$_err_first" != "$_err_project" ] && [ -n "$_err_project" ]; then
        echo "Previous cartog background task failed (project: $_err_project):"
        case "$_err_record" in *$'\n'*) printf '%s\n' "${_err_record#*$'\n'}" ;; esac
    else
        echo "Previous cartog background task failed:"
        [ -z "$_err_record" ] || printf '%s\n' "$_err_record"
    fi
done

# F1b: surface (and clear) a completed deferred update from the last session.
# Guard cat and rm: under `set -e`, an unreadable file (passes -f) or an
# unremovable one (EPERM on a shared dir) would otherwise abort before indexing.
if [ -f "$LAST_UPDATE_FILE" ]; then
    cat "$LAST_UPDATE_FILE" 2>/dev/null || true
    rm -f "$LAST_UPDATE_FILE" || true
fi

# F1c: surface (and clear) a marker left by an interrupted swap. F1c runs before
# B0 forks, so any marker here is from a prior session = a genuinely killed swap.
# Both hooks use this one bare marker (B0 brackets its own apply with it later).
if [ -f "$APPLY_MARKER_FILE" ]; then
    echo "cartog's previous update was interrupted before it finished (likely a fast session restart); it will retry automatically."
    rm -f "$APPLY_MARKER_FILE" || true
fi

# Semver compare: returns 0 iff $1 < $2 component-wise (pre-release suffix
# stripped). Mirrors version_gt in update_on_exit.sh.
version_lt() {
    local IFS=.
    local -a a b
    read -ra a <<< "${1%%-*}"
    read -ra b <<< "${2%%-*}"
    local i
    for ((i=0; i<${#a[@]} || i<${#b[@]}; i++)); do
        local ai="${a[i]:-0}" bi="${b[i]:-0}"
        if [ "$ai" -lt "$bi" ] 2>/dev/null; then return 0; fi
        if [ "$ai" -gt "$bi" ] 2>/dev/null; then return 1; fi
    done
    return 1
}

# True iff `self update` accepts --apply-pending (>= 0.20.0); failed probe → no-op.
supports_deferred_update() {
    local help
    help=$(cartog self update --help 2>&1) || return 1
    printf '%s' "$help" | grep -q -- '--apply-pending'
}

# Catch-up apply at SessionStart: SessionEnd's apply is cancelled by the teardown
# grace window; startup has no deadline. --at-startup ignores this project's own
# serve peer (the swap is fd-safe under it). Runs in the disowned background
# subshell (never blocks); idempotent in the binary, so start+end is safe.
# Returns 0 on a real apply failure too — callers must not abort the pipeline on it.
apply_pending_update_bg() {
    [ -n "$PLUGIN_VERSION" ] || return 0
    command -v cartog >/dev/null 2>&1 || return 0
    supports_deferred_update || return 0
    local rc=0
    # Arm the pin on drift here too (idempotent `--defer --to`). Arming used to
    # live only in the SessionEnd hook, so a user whose sessions never end
    # cleanly (killed terminal, sleep, hook timeout) never converged. A run that
    # arms does NOT also apply: the swap would put this session on a new CLI
    # while the old MCP server is still live, so it waits for the next boundary.
    # A cargo binary is never armed (`--defer` refuses it, exit 3); the drift
    # notice tells that cohort to run `cargo install cartog --force` instead. The
    # apply below still runs for them and still refuses with exit 3, which the
    # `3)` arm turns into an actionable last-error rather than a silent failure.
    if [ -n "$INSTALLED" ] && [ "$SOURCE" != "cargo" ] \
       && version_lt "$INSTALLED" "$PLUGIN_VERSION" && [ "$PENDING" != "$PLUGIN_VERSION" ]; then
        local arm_rc=0
        cartog self update --defer --to "$PLUGIN_VERSION" --quiet || arm_rc=$?
        if [ "$arm_rc" -ne 0 ]; then
            # The foreground line and drift_notice.sh both promised the update
            # would apply at the next boundary. If arming failed there is no
            # intent to apply, so say so rather than let the user wait forever.
            write_machine_error 'cartog could not arm the update to %s (exit %d); it will NOT apply on its own. Run /cartog-install, or `cartog self update --defer --to %s` in a terminal. See %s.\n' \
                "$PLUGIN_VERSION" "$arm_rc" "$PLUGIN_VERSION" "$SESSION_LOG" \
                2>/dev/null && APPLY_ERROR_WRITTEN=1
        fi
        return 0
    fi
    # Bracket the apply with the bare marker (same one the SessionEnd hook uses
    # and F1c surfaces): written before the swap, removed after. A kill in
    # between leaves it for next SessionStart's F1c to surface.
    printf '%s\n' "${PLUGIN_VERSION}" > "$APPLY_MARKER_FILE" 2>/dev/null || true
    cartog self update --apply-pending --quiet --at-startup || rc=$?
    rm -f "$APPLY_MARKER_FILE" 2>/dev/null || true
    # B0 owns LAST_ERROR_FILE for terminal failures; B1/B2 must not clobber it
    # (APPLY_ERROR_WRITTEN guards the pipeline-tail write).
    case "$rc" in
        0|6) ;; # applied/no-op, or peer still up (kept, retries) — not an error
        2|5) write_machine_error 'cartog deferred update failed (exit %d, transient); will retry. See %s.\n' "$rc" "$SESSION_LOG" 2>/dev/null && APPLY_ERROR_WRITTEN=1 ;;
        # 4 = checksum mismatch (fails before any swap — nothing installed);
        # 7 = smoke failure (swapped then rolled back). Distinct, both terminal.
        4) write_machine_error 'cartog update failed checksum verification (exit 4); the tarball was rejected and nothing was installed. Will not retry. Run `cartog self update` in a terminal or /cartog-install. See %s.\n' "$SESSION_LOG" 2>/dev/null && APPLY_ERROR_WRITTEN=1 ;;
        7) write_machine_error 'cartog update failed its smoke test (exit 7) and was rolled back to the previous binary. Will not retry. Run `cartog self update` in a terminal or /cartog-install. See %s.\n' "$SESSION_LOG" 2>/dev/null && APPLY_ERROR_WRITTEN=1 ;;
        3) write_machine_error 'cartog was installed via cargo and cannot be auto-updated; run `cargo install cartog --force`. See %s.\n' "$SESSION_LOG" 2>/dev/null && APPLY_ERROR_WRITTEN=1 ;;
        *) write_machine_error 'cartog deferred update failed (exit %d). See %s.\n' "$rc" "$SESSION_LOG" 2>/dev/null && APPLY_ERROR_WRITTEN=1 ;;
    esac
    return 0
}

# Installed version, armed target and install source, read once from the binary
# (`self version --json`, falling back to `--version` on older binaries). Shared
# by the F3 drift line and B0's startup arm, which must agree on "drifted".
INSTALLED=""
PENDING=""
SOURCE=""
read_version_info() {
    local info
    info="$(cartog self version --json 2>/dev/null)" || info=""
    if [ -n "$info" ]; then
        INSTALLED="$(printf '%s' "$info" | sed -n 's/.*"version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
        PENDING="$(printf '%s' "$info" | sed -n 's/.*"target_version"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
        SOURCE="$(printf '%s' "$info" | sed -n 's/.*"install_source"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
    else
        # `|| INSTALLED=""`: under `pipefail` a broken binary's status propagates
        # out of the assignment and `set -e` aborts the hook before it can fork
        # the background pipeline (no index, no RAG, no session log).
        INSTALLED="$(cartog --version 2>/dev/null | head -n 1 | sed -E 's/^cartog ([^ ]+).*/\1/')" \
            || INSTALLED=""
        PENDING=""
        SOURCE=""
    fi
}

# F3: passive drift warning. Warns only when the installed binary is OLDER than
# the plugin's pinned version — an equal or newer binary (e.g. a deliberate
# manual install ahead of the pin) is left alone. Pending-aware: if a deferred
# update is already armed, it says so instead of nagging to run /cartog-install.
# The actual swap happens at SessionEnd (>=0.14) or via /cartog-install.
#
# Notices go to STDOUT, not stderr: Claude Code injects a SessionStart hook's
# stdout into the model's context, but discards stderr when the hook exits 0.
# This line reaches the MODEL only; the user-visible counterpart is
# drift_notice.sh (a sibling SessionStart command emitting `systemMessage`).
warn_if_drifted() {
    [ -n "$PLUGIN_VERSION" ] || return 0
    [ -n "$INSTALLED" ] || return 0
    # Only an OLDER binary is "drifted". Equal or ahead → nothing to do.
    version_lt "$INSTALLED" "$PLUGIN_VERSION" || return 0
    if [ -n "$PENDING" ]; then
        if [ "$PENDING" = "$PLUGIN_VERSION" ]; then
            # Armed for the current pin. The apply runs at SessionEnd, but only
            # once no other cartog session/watch holds the lock — say so, so a
            # user with a second window open isn't left wondering why nothing
            # changed.
            echo "cartog $PENDING will be applied when this session ends (once any other cartog sessions close)."
        else
            # A deferred update is armed, but the plugin pin has since moved.
            # B0 re-arms to the new pin in the background this session.
            echo "cartog has a deferred update to $PENDING armed, but the plugin now wants $PLUGIN_VERSION — re-arming to $PLUGIN_VERSION; it applies when this session ends."
        fi
        return 0
    fi
    # A cargo-installed binary cannot be swapped by /cartog-install (self update
    # refuses with exit 3); give that cohort the command that actually works
    # rather than a dead-end nudge.
    if [ "$SOURCE" = "cargo" ]; then
        echo "cartog binary $INSTALLED is out of sync with plugin $PLUGIN_VERSION; it was installed via cargo — run \`cargo install cartog --force\` to upgrade."
        return 0
    fi
    # B0 arms the pin in the background this session; the apply follows at the
    # next boundary, so a passive user converges without /cartog-install.
    echo "cartog binary $INSTALLED is out of sync with plugin $PLUGIN_VERSION (arming the update now; it applies when this session ends — run /cartog-install to update sooner)."
}

# Background pipeline (steady-state): RAG setup → RAG index.
run_background_pipeline() {
    local pipeline_rc=0 marker
    marker="$(new_pipeline_marker)"
    APPLY_ERROR_WRITTEN=0
    {
        echo "=== cartog session log $(date '+%Y-%m-%d %H:%M:%S') ==="
        echo "--- B0: apply deferred update (if armed) ---"
        # || true: B0 already returns 0, but guard against set -e on any edge.
        apply_pending_update_bg || true
        echo "--- B1: rag setup (model download) ---"
        if ! cartog rag setup; then
            pipeline_rc=1
            echo "B1 failed; semantic search will use FTS5 only (no reranker)." >&2
        fi
        echo "--- B2: rag index (vector embedding) ---"
        # Heartbeat into the session log, else a multi-minute embed looks hung.
        if ! CARTOG_PROGRESS=1 cartog rag index .; then
            pipeline_rc=1
            echo "B2 failed; vector search unavailable." >&2
        fi
        echo "=== pipeline exit $pipeline_rc ==="
    } >> "$SESSION_LOG" 2>&1

    # B0's actionable update-failure message already points at this log; skip
    # a second, generic banner for the same run.
    if [ "$pipeline_rc" -ne 0 ] && [ "${APPLY_ERROR_WRITTEN:-0}" -eq 0 ]; then
        write_last_error 'See %s for details (pipeline exit %d).\n' "$SESSION_LOG" "$pipeline_rc"
    elif [ "$pipeline_rc" -eq 0 ] && [ "${index_rc:-0}" -eq 0 ]; then
        # index_rc: this session's own F4 failure is kept.
        clear_stale_project_error "$marker"
    fi
    rm -f "$marker" 2>/dev/null || true
    return "$pipeline_rc"
}

# Background pipeline (first install): install.sh → [index → RAG].
# Runs when the binary was missing at SessionStart, so we cannot rely on
# anything from the user's PATH at the time the hook was invoked.
#
# Args:
#   $1 = "1" to run B1/B2/B3 (index + RAG) after install, "0" to install only.
#        Set to "0" when the no-toml gate would have skipped indexing in the
#        foreground (so we don't auto-index a project the user hasn't opted into).
run_install_pipeline() {
    local do_index="${1:-1}"
    local pipeline_rc=0 marker
    marker="$(new_pipeline_marker)"
    {
        echo "=== cartog install + first-index $(date '+%Y-%m-%d %H:%M:%S') ==="
        echo "--- B0: install.sh ---"
        # Pin to PLUGIN_VERSION so the marketplace pin holds. install.sh
        # accepts an empty arg as "latest"; ${VAR:+"$VAR"} expands to nothing
        # when VAR is empty, which is the right fallback (e.g. test fixtures
        # without plugin.json).
        if ! bash "$SCRIPT_DIR/install.sh" ${PLUGIN_VERSION:+"$PLUGIN_VERSION"}; then
            pipeline_rc=1
            echo "B0: install.sh failed; aborting pipeline." >&2
        fi
        if [ "$pipeline_rc" -eq 0 ]; then
            # install.sh may write to ~/.local/bin or CARGO_HOME/bin — probe.
            for _candidate in \
                "${CARTOG_INSTALL_DIR:-}" \
                "$HOME/.local/bin" \
                "${CARGO_INSTALL_ROOT:-${CARGO_HOME:-$HOME/.cargo}}/bin"; do
                [ -n "$_candidate" ] || continue
                if [ -x "$_candidate/cartog" ]; then
                    export PATH="$_candidate:$PATH"
                    break
                fi
            done
            hash -r 2>/dev/null || true
            if ! command -v cartog >/dev/null 2>&1; then
                pipeline_rc=1
                echo "B0: install.sh succeeded but cartog is still not on PATH." >&2
            fi
        fi
        if [ "$pipeline_rc" -eq 0 ] && [ "$do_index" = "1" ]; then
            echo "--- B1: cartog index ---"
            if ! CARTOG_PROGRESS=1 cartog index .; then
                pipeline_rc=1
                echo "B1: index failed; skipping RAG steps (they depend on a valid index)." >&2
            else
                echo "--- B2: rag setup (model download) ---"
                if ! cartog rag setup; then
                    pipeline_rc=1
                    echo "B2: rag setup failed; semantic search will use FTS5 only." >&2
                fi
                echo "--- B3: rag index (vector embedding) ---"
                if ! CARTOG_PROGRESS=1 cartog rag index .; then
                    pipeline_rc=1
                    echo "B3: rag index failed; vector search unavailable." >&2
                fi
            fi
        elif [ "$pipeline_rc" -eq 0 ]; then
            echo "--- no-toml gate active: skipping B1/B2/B3 (run \`cartog init\` then re-launch) ---"
        fi
        echo "=== pipeline exit $pipeline_rc ==="
    } >> "$SESSION_LOG" 2>&1

    if [ "$pipeline_rc" -ne 0 ]; then
        write_last_error 'See %s for details (install pipeline exit %d).\n' "$SESSION_LOG" "$pipeline_rc"
    else
        clear_stale_project_error "$marker"
    fi
    rm -f "$marker" 2>/dev/null || true
    return "$pipeline_rc"
}

# Acquire the lock and fork the chosen pipeline.
# $1 = function name to run inside the background subshell.
# Remaining args are forwarded to the function.
fork_background() {
    local pipeline_fn="$1"
    shift
    # Fail loudly if the dispatched function doesn't exist — a typo here would
    # otherwise produce a green "background tasks started" with no actual work
    # and no last-error to surface next session.
    if ! declare -F "$pipeline_fn" >/dev/null; then
        echo "Internal error: pipeline function '$pipeline_fn' is not defined." >&2
        write_last_error 'Internal error: pipeline function %s is not defined (see hook script).\n' \
            "$pipeline_fn"
        return 2
    fi
    # Stale lock (>1h) is removed automatically — handles crashed processes.
    if [ -d "$LOCK_DIR" ]; then
        local lock_mtime
        lock_mtime="$(stat -c %Y "$LOCK_DIR" 2>/dev/null || stat -f %m "$LOCK_DIR" 2>/dev/null || echo 0)"
        case "$lock_mtime" in
            ''|*[!0-9]*) lock_mtime=0 ;;
        esac
        local lock_age=$(( $(date +%s) - lock_mtime ))
        if [ "$lock_age" -gt 3600 ]; then
            echo "Removing stale cartog background lock (${lock_age}s old)."
            rmdir "$LOCK_DIR" 2>/dev/null || true
        fi
    fi
    if mkdir "$LOCK_DIR" 2>/dev/null; then
        (
            trap 'rmdir "$LOCK_DIR" 2>/dev/null' EXIT
            "$pipeline_fn" "$@"
        ) &
        BG_PID=$!
        disown "$BG_PID" 2>/dev/null || true
        echo "cartog background tasks started (PID $BG_PID, log: $SESSION_LOG)"
        return 0
    else
        echo "cartog background pipeline already running (lock: $LOCK_DIR), skipping."
        return 1
    fi
}

# --- Foreground execution starts here ---

# Walk up from cwd looking for .cartog.toml, stopping at the git root — mirrors
# the binary's local_config_path so an intermediate-dir config (monorepo) is
# seen by both. Returns 0 if found.
_find_cartog_toml() {
    local dir; dir="$(pwd)"
    while :; do
        [ -f "$dir/.cartog.toml" ] && return 0
        # Stop at the git root, as the binary's `is_git_root` decides it: a `.git`
        # FILE (worktree, submodule), or a `.git` dir holding HEAD (a hooks-only
        # leftover is not a repo).
        if [ -f "$dir/.git" ] || [ -f "$dir/.git/HEAD" ]; then return 1; fi
        local parent; parent="$(dirname "$dir")"
        [ "$parent" = "$dir" ] && return 1   # filesystem root
        dir="$parent"
    done
}

# Evaluate the consent gate first so we can decide whether the missing-binary
# background pipeline should also index (it should NOT auto-index a project
# the user hasn't opted into). Consent is granted by ANY of three signals,
# mirroring the binary's `allow_index_creation`:
#   1. CARTOG_AUTO_INIT set (index with defaults),
#   2. a `.cartog.toml` at cwd or any ancestor up to the git root,
#   3. the resolved main DB file already exists (Branch 1 — once an index
#      exists the project is de-facto opted in; auto-updates keep working even
#      if the original signal, e.g. CARTOG_AUTO_INIT, is later unset).
_toml_root="${GIT_ROOT:-.}"
_has_toml=0
if [ -n "${CARTOG_AUTO_INIT:-}" ] \
   || _find_cartog_toml \
   || [ -f "$DB_FILE" ]; then
    _has_toml=1
fi

# F2: binary missing → background-install. MCP can't start this session;
# /cartog-install is the explicit repair verb.
if ! command -v cartog >/dev/null 2>&1; then
    echo "cartog binary not on PATH. Installing in background — MCP tools available next session."
    echo "Run /cartog-install to install synchronously or to retry on failure."
    # Pass _has_toml so run_install_pipeline skips B1/B2/B3 when the gate
    # would have skipped indexing in the foreground.
    if ! fork_background run_install_pipeline "$_has_toml"; then
        # Lock held by another process AND binary is missing — the user's
        # "MCP tools available next session" promise won't hold. Surface
        # this (stdout → model context → user) so they don't wait forever.
        echo "Another cartog session is already installing or indexing. If this persists, remove $LOCK_DIR and run /cartog-install."
        write_last_error 'SessionStart could not start install: lock %s held by another process. If stale, remove it and run /cartog-install.\n' \
            "$LOCK_DIR"
    fi
    exit 0
fi

# Workspace folder: no index and no git root here, but indexed projects below.
# Tell the model before its first search; the count comes from `cartog stats`.
# Skipped below 0.39.0: those never print it, and `stats` before 0.30.2 creates
# an index, which would count as consent. Returns 1 when there is nothing to say.
announce_workspace() {
    [ -z "$GIT_ROOT" ] || return 1
    local count version
    version="$(cartog --version 2>/dev/null | head -n 1 | sed -E 's/^cartog ([^ ]+).*/\1/')" || version=""
    [ -n "$version" ] || return 1
    if version_lt "$version" "0.39.0"; then return 1; fi
    count="$(cartog stats 2>/dev/null | sed -n 's/^Index is empty: this folder has no index of its own but holds \([0-9][0-9]*\) indexed project(s).*/\1/p' | head -n 1)" || count=""
    [ -n "$count" ] || return 1
    echo "cartog: this folder has no index of its own but holds $count indexed project(s). Use cartog, not grep, to find and trace code in them."
    # Claude Code exports the plugin's `federated` option to its hooks.
    case "$(printf '%s' "${CLAUDE_PLUGIN_OPTION_FEDERATED:-}" | tr '[:upper:]' '[:lower:]')" in
        1|true|yes|on)
            echo "- Project known: pass \`project\` (its folder name) to cartog_context (how does X work), cartog_search (where is X) or cartog_refs (who calls X)."
            echo "- Project unknown: cartog_search_all, by symbol name, or with \`semantic: true\` for a topic."
            ;;
        *)
            echo "- The plugin's MCP tools cannot read them: its \"Cross-project tools\" option is off. The user can turn it on in /plugin."
            echo "- Until then, in a shell: \`cartog search <name> --all --under .\` finds a symbol, \`cartog rag search \"<question>\" --all --under .\` a topic; then \`cd\` into the project and run \`cartog refs <name>\`."
            ;;
    esac
    echo "- Do not run \`cartog init\` or \`cartog index\` in this folder."
}

# F2a: config gate. If `.cartog.toml` is missing, defer indexing on
# interactive TTY sessions (so the agent can ask the user before running
# `cartog init`). A workspace folder is announced instead, on any session.
# Other non-TTY sessions (CI, piped scripts) exit silently —
# auto-indexing with defaults would write to a location the user didn't
# choose. CARTOG_AUTO_INIT=1 forces indexing regardless.
if [ "$_has_toml" -ne 1 ]; then
    if announce_workspace; then
        exit 0
    fi
    if [ -t 0 ]; then
        echo "No .cartog.toml found at ${_toml_root}."
        echo "Run \`cartog init\` to scaffold one, then re-launch Claude Code."
        echo "Set CARTOG_AUTO_INIT=1 to index with defaults instead."
    fi
    exit 0
fi

# F4: foreground index. Incremental, typically <1s. Failure is recorded
# and surfaced next session; we do NOT abort because the background RAG
# pipeline is independent and reranker + vector search are still useful.
if [ ! -f "$DB_FILE" ]; then
    echo "No cartog index found. Building..."
else
    echo "Updating cartog index..."
fi
index_rc=0
# CARTOG_PROGRESS=1 opts into the non-TTY phase heartbeat so the first (cold)
# index isn't a silent multi-minute wait in this hook. Other callers stay quiet.
CARTOG_PROGRESS=1 cartog index . || index_rc=$?
if [ "$index_rc" -ne 0 ]; then
    echo "cartog index failed (exit $index_rc) — continuing to background pipeline." >&2
    write_last_error 'cartog index . failed (exit %d). See terminal output above.\n' "$index_rc"
fi

# F3: drift warning (arm/apply run in the background pipeline below + at SessionEnd).
# Read once here; the forked pipeline inherits INSTALLED/PENDING/SOURCE.
read_version_info
warn_if_drifted

# Background pipeline.
if fork_background run_background_pipeline; then
    echo "cartog index ready. Reranker + vector search become available once background tasks complete."
else
    echo "cartog index ready."
fi
