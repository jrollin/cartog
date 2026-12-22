//! Core types and utilities for the cartog code graph indexer.
//!
//! Defines the shared data model ([`Symbol`], [`Edge`], [`SymbolKind`], [`EdgeKind`])
//! used by all other cartog crates. Symbol IDs are deterministic and invariant to
//! line movements — built from `file_path:kind:qualified_name`.
//!
//! Also provides [`detect_language`] for mapping file extensions to language names
//! without pulling in tree-sitter grammar dependencies.
#![doc = ""]
#![doc = include_str!("../README.md")]

use std::borrow::Cow;
use std::path::Path;

use serde::Serialize;

mod provenance;
pub use provenance::EdgeProvenance;

/// Emit one progress event per this many work units (files, edges). Shared by
/// the indexer and LSP resolver so every phase throttles at the same cadence.
pub const PROGRESS_STRIDE: u32 = 64;

/// Root-cause message every cancellation bails with. Cross-crate contract:
/// producers `bail!(CANCELLED_MSG)`, consumers [`is_cancelled`].
pub const CANCELLED_MSG: &str = "cancelled";

/// True when `err` is (or wraps) a [`CANCELLED_MSG`] cancellation.
#[must_use]
pub fn is_cancelled(err: &anyhow::Error) -> bool {
    err.root_cause().to_string() == CANCELLED_MSG
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Symbol {
    pub id: String,
    pub name: String,
    pub kind: SymbolKind,
    pub file_path: String,
    pub start_line: u32,
    pub end_line: u32,
    pub start_byte: u32,
    pub end_byte: u32,
    pub parent_id: Option<String>,
    pub signature: Option<String>,
    pub visibility: Visibility,
    pub is_async: bool,
    pub is_test: bool,
    pub docstring: Option<String>,
    pub in_degree: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtree_hash: Option<String>,
}

impl Symbol {
    /// Create a new symbol with a stable ID: `file_path:kind:qualified_name`.
    ///
    /// `parent_name` is the unqualified name chain of the parent symbol (e.g. `"Outer.Inner"`).
    /// It is used to build the stable ID and also stored as `parent_id` (the parent's full ID).
    ///
    /// Optional fields (`signature`, `docstring`) default to `None`,
    /// `visibility` defaults to `Public`, and `is_async`/`is_test` default to `false`.
    /// Use the builder-style setters to override.
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        kind: SymbolKind,
        file_path: &str,
        start_line: u32,
        end_line: u32,
        start_byte: u32,
        end_byte: u32,
        parent_name: Option<&str>,
    ) -> Self {
        let name = name.into();
        let id = symbol_id(file_path, kind, &name, parent_name);
        Self {
            id,
            name,
            kind,
            file_path: file_path.to_string(),
            start_line,
            end_line,
            start_byte,
            end_byte,
            parent_id: None,
            signature: None,
            visibility: Visibility::Public,
            is_async: false,
            is_test: false,
            docstring: None,
            in_degree: 0,
            content_hash: None,
            subtree_hash: None,
        }
    }

    /// Set the parent symbol ID.
    #[must_use]
    pub fn with_parent(mut self, parent_id: Option<&str>) -> Self {
        self.parent_id = parent_id.map(str::to_string);
        self
    }

    /// Set the function/method signature.
    #[must_use]
    pub fn with_signature(mut self, signature: Option<String>) -> Self {
        self.signature = signature;
        self
    }

    /// Set the visibility.
    #[must_use]
    pub fn with_visibility(mut self, visibility: Visibility) -> Self {
        self.visibility = visibility;
        self
    }

    /// Mark as async.
    #[must_use]
    pub fn with_async(mut self, is_async: bool) -> Self {
        self.is_async = is_async;
        self
    }

    /// Mark as a test (test function/method).
    #[must_use]
    pub fn with_test(mut self, is_test: bool) -> Self {
        self.is_test = is_test;
        self
    }

    /// Set the docstring.
    #[must_use]
    pub fn with_docstring(mut self, docstring: Option<String>) -> Self {
        self.docstring = docstring;
        self
    }
}

/// Strip heavy, low-value fields from a value before JSON serialization to save
/// agent tokens. Compact output keeps the navigable shape (ids, names, kinds,
/// locations, scores) and drops bodies, docstrings, and cache hashes.
pub trait Compact {
    /// Drop heavy fields in place. Idempotent.
    fn compact_in_place(&mut self);
}

impl Compact for Symbol {
    /// Drops `docstring` and the cache hashes; keeps `signature` (a small,
    /// high-value shape hint when the body is gone).
    fn compact_in_place(&mut self) {
        self.docstring = None;
        self.content_hash = None;
        self.subtree_hash = None;
    }
}

impl<T: Compact> Compact for Vec<T> {
    fn compact_in_place(&mut self) {
        for item in self.iter_mut() {
            item.compact_in_place();
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SymbolKind {
    Function,
    Class,
    Method,
    Variable,
    Import,
    Interface,
    Enum,
    /// A single member of an enum (Rust variant, C/C++ enumerator, Java/C# constant,
    /// Kotlin/Swift/Dart case). Distinct from [`SymbolKind::Variable`] so an agent can
    /// tell a closed-set member from a mutable binding.
    EnumMember,
    TypeAlias,
    Trait,
    Module,
    Document,
    /// A preprocessor or macro definition (C/C++ `#define`, Rust `macro_rules!`).
    Macro,
    /// A Vue/Svelte/Astro single-file component: one per SFC file, spanning the file.
    Component,
}

/// Every [`SymbolKind`] variant. Kept complete by the wildcard-free match in
/// `SymbolKind::is_listed`, so adding a variant fails to compile until it is listed.
pub const ALL_SYMBOL_KINDS: [SymbolKind; 14] = [
    SymbolKind::Function,
    SymbolKind::Class,
    SymbolKind::Method,
    SymbolKind::Variable,
    SymbolKind::Import,
    SymbolKind::Interface,
    SymbolKind::Enum,
    SymbolKind::EnumMember,
    SymbolKind::TypeAlias,
    SymbolKind::Trait,
    SymbolKind::Module,
    SymbolKind::Document,
    SymbolKind::Macro,
    SymbolKind::Component,
];

impl SymbolKind {
    /// Compile-time completeness guard for [`ALL_SYMBOL_KINDS`]: the match has no
    /// wildcard arm, so a new variant breaks the build until it is added to the list.
    #[cfg(test)]
    #[must_use]
    fn is_listed(self) -> bool {
        let listed = |want: SymbolKind| ALL_SYMBOL_KINDS.contains(&want);
        match self {
            Self::Function => listed(Self::Function),
            Self::Class => listed(Self::Class),
            Self::Method => listed(Self::Method),
            Self::Variable => listed(Self::Variable),
            Self::Import => listed(Self::Import),
            Self::Interface => listed(Self::Interface),
            Self::Enum => listed(Self::Enum),
            Self::EnumMember => listed(Self::EnumMember),
            Self::TypeAlias => listed(Self::TypeAlias),
            Self::Trait => listed(Self::Trait),
            Self::Module => listed(Self::Module),
            Self::Document => listed(Self::Document),
            Self::Macro => listed(Self::Macro),
            Self::Component => listed(Self::Component),
        }
    }

    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Class => "class",
            Self::Method => "method",
            Self::Variable => "variable",
            Self::Import => "import",
            Self::Interface => "interface",
            Self::Enum => "enum",
            Self::EnumMember => "enum_member",
            Self::TypeAlias => "type_alias",
            Self::Trait => "trait",
            Self::Module => "module",
            Self::Document => "document",
            Self::Macro => "macro",
            Self::Component => "component",
        }
    }
}

impl std::str::FromStr for SymbolKind {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "function" => Ok(Self::Function),
            "class" => Ok(Self::Class),
            "method" => Ok(Self::Method),
            "variable" => Ok(Self::Variable),
            "import" => Ok(Self::Import),
            "interface" => Ok(Self::Interface),
            "enum" => Ok(Self::Enum),
            "enum_member" => Ok(Self::EnumMember),
            "type_alias" => Ok(Self::TypeAlias),
            "trait" => Ok(Self::Trait),
            "module" => Ok(Self::Module),
            "document" => Ok(Self::Document),
            "macro" => Ok(Self::Macro),
            "component" => Ok(Self::Component),
            _ => Err(anyhow::anyhow!("unknown symbol kind: '{s}'")),
        }
    }
}

impl std::fmt::Display for SymbolKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Public,
    Private,
    Protected,
}

impl Visibility {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Private => "private",
            Self::Protected => "protected",
        }
    }

    /// Parse a visibility string, defaulting to `Public` for unknown values.
    #[must_use]
    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "private" => Self::Private,
            "protected" => Self::Protected,
            _ => Self::Public,
        }
    }
}

impl std::fmt::Display for Visibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, schemars::JsonSchema)]
pub struct Edge {
    pub source_id: String,
    pub target_name: String,
    pub target_id: Option<String>,
    pub kind: EdgeKind,
    pub file_path: String,
    pub line: u32,
    /// Which tier/source resolved `target_id`. `None` at extraction and for edges
    /// resolved before provenance tracking existed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provenance: Option<EdgeProvenance>,
}

impl Edge {
    /// Create a new edge with `target_id` set to `None` (resolved later by `db.resolve_edges()`).
    #[must_use]
    pub fn new(
        source_id: impl Into<String>,
        target_name: impl Into<String>,
        kind: EdgeKind,
        file_path: &str,
        line: u32,
    ) -> Self {
        Self {
            source_id: source_id.into(),
            target_name: target_name.into(),
            target_id: None,
            kind,
            file_path: file_path.to_string(),
            line,
            provenance: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum EdgeKind {
    Calls,
    Imports,
    Inherits,
    References,
    Raises,
    Implements,
    TypeOf,
}

impl EdgeKind {
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Calls => "calls",
            Self::Imports => "imports",
            Self::Inherits => "inherits",
            Self::References => "references",
            Self::Raises => "raises",
            Self::Implements => "implements",
            Self::TypeOf => "type_of",
        }
    }
}

impl std::str::FromStr for EdgeKind {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "calls" => Ok(Self::Calls),
            "imports" => Ok(Self::Imports),
            "inherits" => Ok(Self::Inherits),
            "references" => Ok(Self::References),
            "raises" => Ok(Self::Raises),
            "implements" => Ok(Self::Implements),
            "type_of" => Ok(Self::TypeOf),
            _ => Err(anyhow::anyhow!("unknown edge kind: '{s}'")),
        }
    }
}

impl std::fmt::Display for EdgeKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileInfo {
    pub path: String,
    pub last_modified: f64,
    pub hash: String,
    pub language: String,
    pub num_symbols: u32,
}

#[derive(Debug, Clone, Serialize, schemars::JsonSchema)]
pub struct ChangesResult {
    pub changed_files: Vec<String>,
    pub symbols: Vec<Symbol>,
}

/// Percent-escape the ID separators (`%` first, then `.`/`:`) in a leaf-name
/// segment so a name containing `.`/`:` can't be confused with a structural `.`
/// join or a boundary `:`. Identity for any string free of `% . :` (every
/// ordinary identifier), so common-case IDs stay byte-for-byte unchanged; only
/// composite leaves (dotted imports, `.`/`:`-bearing markdown headings) differ.
fn escape_segment(s: &str) -> Cow<'_, str> {
    if !s.contains(['%', '.', ':']) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '%' => out.push_str("%25"),
            '.' => out.push_str("%2E"),
            ':' => out.push_str("%3A"),
            other => out.push(other),
        }
    }
    Cow::Owned(out)
}

/// `text` with control characters (tab excepted) replaced, so a name or path
/// taken from a repository cannot forge lines in plain-text output.
#[must_use]
pub fn printable(text: &str) -> Cow<'_, str> {
    let forges = |c: char| (c.is_control() && c != '\t') || matches!(c, '\u{2028}' | '\u{2029}');
    if !text.contains(forges) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(text.replace(forges, "\u{FFFD}"))
}

/// `root` without the Windows `\\?\` prefix that `canonicalize` adds: external
/// tools (git, Docker) refuse it. A verbatim UNC path becomes a plain UNC one.
#[must_use]
pub fn without_verbatim_prefix(root: &Path) -> String {
    let s = root.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        // A degenerate `\\?\UNC\` must not collapse to a bare `\\`.
        Some(rest) => match rest.strip_prefix(r"UNC\") {
            Some(unc) if !unc.is_empty() => format!(r"\\{unc}"),
            _ => rest.to_string(),
        },
        None => s.to_string(),
    }
}

/// Build a stable symbol ID: `file_path:kind:qualified_name`
///
/// The qualified name encodes the parent chain using `.` separators:
/// - Top-level function: `src/auth.py:function:validate`
/// - Method in class:    `src/auth.py:method:TokenService.validate`
/// - Nested class:       `src/auth.py:class:Outer.Inner`
///
/// This ID is stable across line movements within a file. `kind` is typed so a
/// mistyped kind fails to compile rather than silently mis-forming the ID.
///
/// The leaf `name` is separator-escaped so a leaf containing `.`/`:` cannot
/// collide with a structural join or boundary (a collision is a silent DB
/// overwrite). `parent_name` is emitted raw: its `.` separators are structural,
/// and today every extractor builds it from bare-identifier segments, so it
/// carries no injected separators. That invariant is assumed, not enforced here:
/// a future extractor that nests children under a separator-bearing name would
/// reopen the collision on the parent side. If that ever happens, escape each
/// segment in `qualified()` (where the boundary is known) rather than only here.
#[must_use]
pub fn symbol_id(
    file_path: &str,
    kind: SymbolKind,
    name: &str,
    parent_name: Option<&str>,
) -> String {
    let kind = kind.as_str();
    let name = escape_segment(name);
    match parent_name {
        Some(pn) => format!("{file_path}:{kind}:{pn}.{name}"),
        None => format!("{file_path}:{kind}:{name}"),
    }
}

/// Whether `dir` is a git repository root.
///
/// A `.git` file (worktree, submodule) counts; a `.git` directory only with a
/// `HEAD`, since a leftover hooks-only `.git` would swallow a whole workspace.
#[must_use]
pub fn is_git_root(dir: &Path) -> bool {
    let git = dir.join(".git");
    git.is_file() || git.join("HEAD").is_file()
}

/// The main checkout's root when `dir` is a linked git worktree.
///
/// `None` for a main checkout, a submodule, or a worktree of a bare repository.
/// Also `None` unless the link is mutual: the gitdir sits in `<common>/worktrees/`
/// and names this checkout's `.git`, which a `.git` file alone cannot forge.
#[must_use]
pub fn linked_worktree_main(dir: &Path) -> Option<std::path::PathBuf> {
    let link = std::fs::read_to_string(dir.join(".git")).ok()?;
    // Relative targets are relative to the file that names them; `join` keeps absolute ones.
    let gitdir = dir
        .join(link.strip_prefix("gitdir:")?.trim())
        .canonicalize()
        .ok()?;
    // Only linked worktrees have `commondir`; a submodule's gitdir does not.
    let common = std::fs::read_to_string(gitdir.join("commondir")).ok()?;
    let common = gitdir.join(common.trim()).canonicalize().ok()?;
    if common.file_name()? != ".git" || gitdir.parent()? != common.join("worktrees") {
        return None;
    }
    let back = std::fs::read_to_string(gitdir.join("gitdir")).ok()?;
    let back = gitdir.join(back.trim()).canonicalize().ok()?;
    if back != dir.join(".git").canonicalize().ok()? {
        return None;
    }
    Some(common.parent()?.to_path_buf())
}

/// Map file extension to language name.
#[must_use]
pub fn detect_language(path: &Path) -> Option<&'static str> {
    let ext = path.extension()?.to_str()?;
    match ext {
        "py" | "pyi" => Some("python"),
        "ts" => Some("typescript"),
        "tsx" => Some("tsx"),
        "js" | "jsx" | "mjs" | "cjs" => Some("javascript"),
        "rs" => Some("rust"),
        "go" => Some("go"),
        "rb" => Some("ruby"),
        "java" => Some("java"),
        "c" => Some("c"),
        // The C++ grammar is a superset that parses C headers identically, while
        // the C grammar silently MISparses C++ (no has_error) — so `.h` goes to C++.
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" | "h" => Some("cpp"),
        "cs" => Some("csharp"),
        "php" => Some("php"),
        "dart" => Some("dart"),
        "swift" => Some("swift"),
        "kt" | "kts" => Some("kotlin"),
        "vue" => Some("vue"),
        "svelte" => Some("svelte"),
        "astro" => Some("astro"),
        "md" => Some("markdown"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_verbatim_prefix_strips_windows_verbatim_prefix() {
        // canonicalize on Windows yields `\\?\C:\...`; Docker `-v` rejects the
        // verbatim prefix, so it must be stripped before substitution.
        assert_eq!(
            without_verbatim_prefix(Path::new(r"\\?\C:\Users\me\proj")),
            r"C:\Users\me\proj"
        );
        // Verbatim-UNC is restored to a plain UNC path, not left as `UNC\...`.
        assert_eq!(
            without_verbatim_prefix(Path::new(r"\\?\UNC\server\share\proj")),
            r"\\server\share\proj"
        );
        // Unix paths (no prefix) pass through unchanged.
        assert_eq!(
            without_verbatim_prefix(Path::new("/home/me/proj")),
            "/home/me/proj"
        );
    }

    #[test]
    fn printable_replaces_line_forging_characters_and_keeps_tabs() {
        let got = printable("a\n  b\r\u{1b}[2J\u{2028}\tc");

        assert_eq!(got, "a\u{FFFD}  b\u{FFFD}\u{FFFD}[2J\u{FFFD}\tc");
    }

    #[test]
    fn a_git_dir_needs_head_to_be_a_root_but_a_git_file_does_not() {
        let tmp = std::env::temp_dir().join(format!("cartog-core-gitroot-{}", std::process::id()));
        let (stray, repo, worktree) = (tmp.join("stray"), tmp.join("repo"), tmp.join("wt"));
        std::fs::create_dir_all(stray.join(".git/hooks")).unwrap();
        std::fs::create_dir_all(repo.join(".git")).unwrap();
        std::fs::write(repo.join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        std::fs::create_dir_all(&worktree).unwrap();
        std::fs::write(worktree.join(".git"), "gitdir: /elsewhere\n").unwrap();

        let seen = [
            is_git_root(&stray),
            is_git_root(&repo),
            is_git_root(&worktree),
        ];
        std::fs::remove_dir_all(&tmp).unwrap();

        assert_eq!(seen, [false, true, true]);
    }

    /// Lay out `<tmp>/<gitdir>` with an optional `commondir`, linked from `<tmp>/wt/.git`.
    fn linked(tag: &str, gitdir: &str, commondir: Option<&str>) -> (std::path::PathBuf, bool) {
        let tmp = std::env::temp_dir().join(format!("cartog-core-{tag}-{}", std::process::id()));
        let (wt, git) = (tmp.join("wt"), tmp.join(gitdir));
        std::fs::create_dir_all(&wt).unwrap();
        std::fs::create_dir_all(&git).unwrap();
        std::fs::write(wt.join(".git"), format!("gitdir: ../{gitdir}\n")).unwrap();
        let back = wt.join(".git").canonicalize().unwrap();
        std::fs::write(git.join("gitdir"), format!("{}\n", back.display())).unwrap();
        if let Some(common) = commondir {
            std::fs::write(git.join("commondir"), format!("{common}\n")).unwrap();
        }
        let main = tmp.join("main").canonicalize().ok();
        let found = linked_worktree_main(&wt) == main && main.is_some();
        (tmp, found)
    }

    #[test]
    fn linked_worktree_resolves_relative_gitdir_and_commondir() {
        let (tmp, found) = linked("linked", "main/.git/worktrees/wt", Some("../.."));
        std::fs::remove_dir_all(tmp).unwrap();
        assert!(found);
    }

    #[test]
    fn submodule_and_bare_repo_worktree_have_no_main_checkout() {
        let (sub, _) = linked("sub", "main/.git/modules/wt", None);
        let (bare, _) = linked("bare", "repo.git/worktrees/wt", Some("../.."));

        let seen = [&sub, &bare].map(|t| linked_worktree_main(&t.join("wt")));
        std::fs::remove_dir_all(sub).unwrap();
        std::fs::remove_dir_all(bare).unwrap();

        assert_eq!(seen, [None, None]);
    }

    #[test]
    fn compact_clears_drop_set_keeps_signature() {
        let mut sym = Symbol::new("f", SymbolKind::Function, "a.rs", 1, 2, 0, 10, None)
            .with_signature(Some("fn f() -> u32".into()))
            .with_docstring(Some("does a thing".into()));
        sym.content_hash = Some("abc".into());
        sym.subtree_hash = Some("def".into());

        sym.compact_in_place();

        assert_eq!(sym.signature.as_deref(), Some("fn f() -> u32"));
        assert_eq!(sym.name, "f");
        assert_eq!(sym.docstring, None);
        assert_eq!(sym.content_hash, None);
        assert_eq!(sym.subtree_hash, None);
    }

    #[test]
    fn hash_fields_skip_serializing_when_none() {
        let sym = Symbol::new("f", SymbolKind::Function, "a.rs", 1, 2, 0, 10, None);
        let v = serde_json::to_value(&sym).unwrap();
        let obj = v.as_object().unwrap();
        assert!(!obj.contains_key("content_hash"));
        assert!(!obj.contains_key("subtree_hash"));
    }

    #[test]
    fn is_cancelled_matches_bare_and_context_wrapped() {
        use anyhow::Context;
        let bare = anyhow::anyhow!(CANCELLED_MSG);
        assert!(is_cancelled(&bare));
        // A .context()-wrapped cancel still matches via the cause chain — the
        // contract relies on this (the indexer wraps the LSP cancel).
        let wrapped = Err::<(), _>(bare)
            .context("resolving LSP edges for root /x")
            .unwrap_err();
        assert!(is_cancelled(&wrapped));
        // A non-cancel error must not match.
        assert!(!is_cancelled(&anyhow::anyhow!("disk full")));
    }

    #[test]
    fn stable_id_top_level() {
        assert_eq!(
            symbol_id("src/auth.py", SymbolKind::Function, "validate", None),
            "src/auth.py:function:validate"
        );
    }

    #[test]
    fn stable_id_with_parent() {
        assert_eq!(
            symbol_id(
                "src/auth.py",
                SymbolKind::Method,
                "validate",
                Some("TokenService")
            ),
            "src/auth.py:method:TokenService.validate"
        );
    }

    #[test]
    fn stable_id_nested_parent() {
        assert_eq!(
            symbol_id(
                "src/auth.py",
                SymbolKind::Method,
                "do_work",
                Some("Outer.Inner")
            ),
            "src/auth.py:method:Outer.Inner.do_work"
        );
    }

    #[test]
    fn stable_id_invariant_to_line_changes() {
        let sym_at_line_10 = Symbol::new(
            "validate",
            SymbolKind::Function,
            "src/auth.py",
            10,
            20,
            100,
            500,
            None,
        );
        let sym_at_line_50 = Symbol::new(
            "validate",
            SymbolKind::Function,
            "src/auth.py",
            50,
            60,
            800,
            1200,
            None,
        );
        assert_eq!(sym_at_line_10.id, sym_at_line_50.id);
    }

    #[test]
    fn stable_id_differs_by_kind() {
        let func_id = symbol_id("f.py", SymbolKind::Function, "foo", None);
        let var_id = symbol_id("f.py", SymbolKind::Variable, "foo", None);
        assert_ne!(func_id, var_id);
    }

    #[test]
    fn symbol_id_matches_symbol_new_id_for_the_same_kind() {
        // Extractor-built edge-source ids must equal the symbol's own .id.
        let sym = Symbol::new(
            "validate",
            SymbolKind::Method,
            "src/auth.py",
            10,
            20,
            100,
            500,
            Some("TokenService"),
        );
        assert_eq!(
            sym.id,
            symbol_id(
                "src/auth.py",
                SymbolKind::Method,
                "validate",
                Some("TokenService")
            )
        );
    }

    use proptest::prelude::*;

    /// Every [`SymbolKind`] variant, shared with the rest of the workspace.
    const ALL_KINDS: [SymbolKind; 14] = ALL_SYMBOL_KINDS;

    /// Exercises the wildcard-free guard that keeps [`ALL_SYMBOL_KINDS`] complete.
    #[test]
    fn all_symbol_kinds_lists_every_variant() {
        for kind in ALL_SYMBOL_KINDS {
            assert!(kind.is_listed(), "{kind:?} missing from ALL_SYMBOL_KINDS");
        }
    }

    /// Strategy over every [`SymbolKind`] variant.
    fn any_kind() -> impl Strategy<Value = SymbolKind> {
        proptest::sample::select(ALL_KINDS.to_vec())
    }

    /// Component string: mix of ordinary identifier chars and the `:`/`.`
    /// separators so the generator probes separator-injection collisions.
    fn component() -> impl Strategy<Value = String> {
        proptest::string::string_regex("[A-Za-z0-9_.:/]{0,8}").unwrap()
    }

    proptest! {
        /// Same logical tuple always yields the same ID.
        #[test]
        fn symbol_id_is_deterministic(
            file in component(),
            kind in any_kind(),
            name in component(),
            parent in proptest::option::of(component()),
        ) {
            let a = symbol_id(&file, kind, &name, parent.as_deref());
            let b = symbol_id(&file, kind, &name, parent.as_deref());
            prop_assert_eq!(a, b);
        }

        /// Distinct logical tuples must yield distinct IDs (a collision is a
        /// silent DB overwrite). Drives the realistic vector directly: method
        /// `name` of `parent` vs a top-level symbol named `parent.name`.
        #[test]
        fn symbol_id_is_injective(
            file in component(),
            kind in any_kind(),
            parent in "[A-Za-z0-9_]{1,6}",
            name in "[A-Za-z0-9_]{1,6}",
        ) {
            let id_a = symbol_id(&file, kind, &name, Some(&parent));
            let merged = format!("{parent}.{name}");
            let id_b = symbol_id(&file, kind, &merged, None);
            prop_assert_ne!(id_a, id_b);
        }
    }

    /// `FromStr` has a `_ =>` arm, so a variant missing from it compiles but never
    /// decodes back from the DB (silently defaulting to `variable`). `ALL_KINDS` is
    /// compiler-checked complete, so iterating it catches the omission here.
    #[test]
    fn every_kind_round_trips_through_its_wire_string() {
        for kind in ALL_KINDS {
            let wire = kind.as_str();
            let parsed: SymbolKind = wire
                .parse()
                .unwrap_or_else(|_| panic!("kind {wire:?} has no FromStr arm"));
            assert_eq!(parsed, kind, "round-trip mismatch for {wire:?}");
        }
    }

    /// Two variants sharing a wire string would make DB rows ambiguous.
    #[test]
    fn kind_wire_strings_are_unique() {
        let mut seen = std::collections::HashSet::new();
        for kind in ALL_KINDS {
            assert!(
                seen.insert(kind.as_str()),
                "duplicate wire string {:?}",
                kind.as_str()
            );
        }
    }

    #[test]
    fn symbol_id_separates_dotted_leaf_from_parent_join() {
        // Regression for the proptest-found collision (silent DB overwrite).
        let method = symbol_id("f", SymbolKind::Method, "a", Some("0"));
        let dotted = symbol_id("f", SymbolKind::Method, "0.a", None);
        assert_eq!(method, "f:method:0.a");
        assert_eq!(dotted, "f:method:0%2Ea");
        assert_ne!(method, dotted);
    }

    #[test]
    fn symbol_id_is_identity_for_bare_identifiers() {
        // Ordinary names stay byte-identical (existing DBs + extractor assertions).
        assert_eq!(
            symbol_id(
                "src/auth.py",
                SymbolKind::Method,
                "validate",
                Some("Outer.Inner")
            ),
            "src/auth.py:method:Outer.Inner.validate"
        );
    }

    #[test]
    fn symbol_id_escapes_colon_in_leaf() {
        // A `:` in the leaf would otherwise blur the kind/qname boundary.
        let escaped = symbol_id("f", SymbolKind::Import, "a:b", None);
        assert_eq!(escaped, "f:import:a%3Ab");
        assert_ne!(escaped, "f:import:a:b");
    }

    #[test]
    fn symbol_id_escapes_percent_in_leaf() {
        // `%` is escaped first so the mapping stays injective (a literal `%2E`
        // must not be confused with an escaped `.`).
        let escaped = symbol_id("f", SymbolKind::Import, "a%2Eb", None);
        assert_eq!(escaped, "f:import:a%252Eb");
        assert_ne!(escaped, "f:import:a%2Eb");
    }

    #[test]
    fn test_detect_language() {
        assert_eq!(detect_language(Path::new("src/main.py")), Some("python"));
        assert_eq!(detect_language(Path::new("lib.pyi")), Some("python"));
        assert_eq!(detect_language(Path::new("app.ts")), Some("typescript"));
        assert_eq!(detect_language(Path::new("App.tsx")), Some("tsx"));
        assert_eq!(detect_language(Path::new("index.js")), Some("javascript"));
        assert_eq!(detect_language(Path::new("util.mjs")), Some("javascript"));
        assert_eq!(detect_language(Path::new("main.rs")), Some("rust"));
        assert_eq!(detect_language(Path::new("server.go")), Some("go"));
        assert_eq!(detect_language(Path::new("app.rb")), Some("ruby"));
        assert_eq!(detect_language(Path::new("README.md")), Some("markdown"));
        assert_eq!(detect_language(Path::new("Makefile")), None);
        assert_eq!(detect_language(Path::new("Main.java")), Some("java"));
        assert_eq!(detect_language(Path::new("Program.cs")), Some("csharp"));
        assert_eq!(detect_language(Path::new("main.c")), Some("c"));
        assert_eq!(detect_language(Path::new("service.cpp")), Some("cpp"));
        assert_eq!(detect_language(Path::new("service.cc")), Some("cpp"));
        assert_eq!(detect_language(Path::new("service.cxx")), Some("cpp"));
        assert_eq!(detect_language(Path::new("service.hpp")), Some("cpp"));
        assert_eq!(detect_language(Path::new("service.hh")), Some("cpp"));
        assert_eq!(detect_language(Path::new("service.hxx")), Some("cpp"));
        // `.h` routes to the C++ extractor by design (superset grammar).
        assert_eq!(detect_language(Path::new("service.h")), Some("cpp"));
        assert_eq!(detect_language(Path::new("Service.php")), Some("php"));
        assert_eq!(detect_language(Path::new("main.dart")), Some("dart"));
        assert_eq!(detect_language(Path::new("App.swift")), Some("swift"));
        assert_eq!(detect_language(Path::new("Main.kt")), Some("kotlin"));
        assert_eq!(
            detect_language(Path::new("build.gradle.kts")),
            Some("kotlin")
        );
        assert_eq!(detect_language(Path::new("App.vue")), Some("vue"));
        assert_eq!(detect_language(Path::new("App.svelte")), Some("svelte"));
        assert_eq!(detect_language(Path::new("index.astro")), Some("astro"));
    }
}
