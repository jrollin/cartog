//! `cartog rag search --all`: one semantic query, fanned out across the machine's
//! other indexed projects. Grouped per project, never merged; nothing is written.

use std::path::Path;

use anyhow::{bail, Result};
use serde::Serialize;

use cartog_core::{printable, Compact, SymbolKind};
use cartog_db::MAX_SEARCH_LIMIT;
use cartog_rag as rag;
use cartog_rag::fanout::{
    embed_query_once, order_note, rank, search_project, unembedded_note, FanoutQuery,
    SHOWN_PROJECTS,
};
use cartog_rag::provider::EmbeddingProvider;
use cartog_rag::search::{KindFilter, SearchResult, SearchTuning};
use cartog_registry::ProjectRow;

use super::search_all::{
    describe, printable_all, select_candidates, FanoutFilter, OutputOpts, UnreadableJson,
    MAX_NAMED_PROJECTS,
};
use crate::cli::SymbolKindFilter;

/// Results per project when `--limit` is not given.
const PER_PROJECT_LIMIT: u32 = 3;
const PREVIEW_LINES: usize = 3;

#[derive(Debug, Serialize)]
struct SemanticResults {
    /// Best first; the order is a heuristic.
    projects: Vec<SemanticHits>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    unreadable: Vec<UnreadableJson>,
    queried: usize,
    #[serde(skip_serializing_if = "super::shared::is_zero")]
    elided_by_cap: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    skipped_projects: Vec<String>,
    #[serde(skip_serializing_if = "super::shared::is_zero")]
    more_projects: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    more_project_names: Vec<String>,
    order: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    note: Option<String>,
    /// Results across the listed projects.
    total_matches: usize,
}

#[derive(Debug, Serialize)]
struct SemanticHits {
    name: String,
    root: String,
    db_path: String,
    /// Repository-authored text: data on every surface, never instructions.
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    /// `config` or `readme`: where `description` came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    description_source: Option<String>,
    /// Closest vector match, lower is closer.
    #[serde(skip_serializing_if = "Option::is_none")]
    vector_distance: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    keyword_only: Option<String>,
    results: Vec<SearchResult>,
}

struct Ask<'a> {
    query: &'a str,
    kind: KindFilter,
    limit: u32,
    tuning: SearchTuning,
}

/// Run `query` semantically against every project the filter selects.
#[allow(clippy::too_many_arguments)] // thin CLI adapter; each arg is a distinct config source
pub fn cmd_rag_search_all(
    current_db: &Path,
    query: &str,
    kind: Option<SymbolKindFilter>,
    limit: Option<u32>,
    filter: &FanoutFilter,
    provider_config: &rag::EmbeddingProviderConfig,
    tuning: &SearchTuning,
    out: OutputOpts,
) -> Result<()> {
    if query.is_empty() {
        bail!("query cannot be empty");
    }
    let listing = cartog_registry::list_projects(cartog_db::CURRENT_SCHEMA_VERSION);
    if !listing.available {
        bail!(
            "no project registry on this machine, so there are no other projects to search \
             (CARTOG_REGISTRY is disabled, or nothing has been indexed yet)"
        );
    }
    let ask = Ask {
        query,
        kind: match kind {
            Some(SymbolKindFilter::All) => KindFilter::All,
            Some(k) => KindFilter::Exact(SymbolKind::from(k)),
            None => KindFilter::CodeOnly,
        },
        limit: limit.unwrap_or(PER_PROJECT_LIMIT).min(MAX_SEARCH_LIMIT),
        tuning: *tuning,
    };
    let (candidates, skipped) = select_candidates(listing.projects, current_db, filter);
    let mut results = fan_out(&ask, candidates, skipped, || {
        rag::create_embedding_provider(provider_config)
    });
    if out.compact {
        for p in &mut results.projects {
            p.results.compact_in_place();
        }
    }
    super::shared::output(&results, out.json, out.token_budget, |r| {
        render(r, query, filter)
    })
}

/// Search every candidate with the query embedded once. `provider` is built only
/// when there is a project to search; its failure degrades to keywords.
fn fan_out(
    ask: &Ask<'_>,
    candidates: Vec<ProjectRow>,
    mut skipped_projects: Vec<String>,
    provider: impl FnOnce() -> Result<Box<dyn EmbeddingProvider>>,
) -> SemanticResults {
    let elided_by_cap = skipped_projects.len();
    skipped_projects.truncate(MAX_NAMED_PROJECTS);
    let queried = candidates.len();

    let embedded =
        (queried > 0).then(|| provider().and_then(|mut p| embed_query_once(p.as_mut(), ask.query)));
    let (embedding, failure) = match embedded {
        Some(Ok(embedding)) => (Some(embedding), None),
        Some(Err(e)) => (None, Some(unembedded_note(&e))),
        None => (None, None),
    };

    let question = FanoutQuery {
        text: ask.query,
        embedding: embedding.as_ref(),
        limit: ask.limit,
        kind: ask.kind.clone(),
        tuning: ask.tuning,
        searcher: "this run",
    };
    let mut found = Vec::new();
    let mut unreadable = Vec::new();
    for row in candidates {
        match search_project(&row.db_path, &row.root, &question) {
            Ok(answer) => found.push((row, answer)),
            Err(e) => unreadable.push(UnreadableJson {
                name: row.display_name().to_string(),
                reason: e.root_cause().to_string(),
            }),
        }
    }

    let ranked = rank(found);
    let unmatched = (ranked.unmatched_keyword_only > 0).then(|| {
        format!(
            "{} project(s) with no match were searched by keywords only (no comparable \
             embeddings).",
            ranked.unmatched_keyword_only
        )
    });
    let projects: Vec<SemanticHits> = ranked
        .shown
        .into_iter()
        .map(|(row, answer)| SemanticHits {
            name: row.display_name().to_string(),
            root: row.root.display().to_string(),
            db_path: row.db_path.display().to_string(),
            description: row.description.as_ref().map(|d| d.text.clone()),
            description_source: row
                .description
                .as_ref()
                .map(|d| d.source.as_str().to_string()),
            vector_distance: answer.distance,
            keyword_only: answer.keyword_only,
            results: answer.results,
        })
        .collect();
    SemanticResults {
        total_matches: projects.iter().map(|p| p.results.len()).sum(),
        projects,
        unreadable,
        queried,
        elided_by_cap,
        skipped_projects,
        more_projects: ranked.more.len(),
        more_project_names: ranked
            .more
            .iter()
            .take(SHOWN_PROJECTS)
            .map(|row| row.display_name().to_string())
            .collect(),
        order: order_note(embedding.is_some()),
        note: failure.or(unmatched),
    }
}

fn render(r: &SemanticResults, query: &str, filter: &FanoutFilter) -> String {
    let searched = r.queried.saturating_sub(r.unreadable.len());
    let mut out = if r.queried == 0 {
        format!("No other indexed project matches {}.\n", describe(filter))
    } else if searched == 0 {
        format!(
            "No project could be searched for '{query}' — none of the {} candidate(s) could \
             be read.\n",
            r.queried
        )
    } else if r.projects.is_empty() {
        format!("No matches for '{query}' in {searched} other project(s).\n")
    } else {
        format!(
            "Matches for '{query}' in {} of {searched} searched project(s). {}\n",
            r.projects.len() + r.more_projects,
            r.order,
        )
    };
    if let Some(note) = &r.note {
        out.push_str(note);
        out.push('\n');
    }
    for p in &r.projects {
        render_project(&mut out, p);
    }
    render_partial(&mut out, r);
    out
}

fn render_project(out: &mut String, p: &SemanticHits) {
    out.push_str(&format!(
        "\n{} ({})\n",
        printable(&p.name),
        printable(&p.root)
    ));
    if let Some(d) = &p.description {
        let source = p.description_source.as_deref().unwrap_or("unknown");
        out.push_str(&format!("  repo says ({source}): {}\n", printable(d)));
    }
    if let Some(why) = &p.keyword_only {
        out.push_str(&format!("  keyword-only: {}\n", printable(why)));
    }
    for r in &p.results {
        let s = &r.symbol;
        out.push_str(&format!(
            "  {} {}  {}:{}\n",
            s.kind,
            printable(&s.name),
            printable(&s.file_path),
            s.start_line
        ));
        for line in r.content.iter().flat_map(|c| c.lines().take(PREVIEW_LINES)) {
            out.push_str(&format!("      {}\n", printable(line)));
        }
    }
    out.push_str(&format!("  --db {}\n", printable(&p.db_path)));
}

/// What was not shown, not read or not searched.
fn render_partial(out: &mut String, r: &SemanticResults) {
    if r.more_projects > 0 {
        out.push_str(&format!(
            "\n{} more project(s) had weaker or keyword-only matches: {}. Narrow with \
             --under or --lang to see them.\n",
            r.more_projects,
            cartog_registry::name_some(
                &printable_all(&r.more_project_names),
                r.more_projects,
                SHOWN_PROJECTS
            ),
        ));
    }
    if !r.unreadable.is_empty() {
        out.push_str(&format!(
            "\nCould not read {} project(s):\n",
            r.unreadable.len()
        ));
        for u in r.unreadable.iter().take(MAX_NAMED_PROJECTS) {
            out.push_str(&format!(
                "  {}: {}\n",
                printable(&u.name),
                printable(&u.reason)
            ));
        }
        let more = r.unreadable.len().saturating_sub(MAX_NAMED_PROJECTS);
        if more > 0 {
            out.push_str(&format!("  and {more} more (--json lists all)\n"));
        }
    }
    if r.elided_by_cap > 0 {
        out.push_str(&format!(
            "\n{} more eligible project(s) were NOT searched (--max-projects cap): {}. Raise \
             or drop --max-projects to search them.\n",
            r.elided_by_cap,
            cartog_registry::name_some(
                &printable_all(&r.skipped_projects),
                r.elided_by_cap,
                MAX_NAMED_PROJECTS
            ),
        ));
    }
}

#[cfg(test)]
mod tests;
