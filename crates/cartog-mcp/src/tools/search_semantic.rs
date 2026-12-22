//! `cartog_search_all` with `semantic: true`.

use std::sync::Mutex;

use rmcp::ErrorData as McpError;

use cartog_rag::fanout::{
    embed_query_once, order_note, rank, search_project, unembedded_note, FanoutQuery,
};
use cartog_rag::provider::EmbeddingProvider;
use cartog_rag::search::{KindFilter, SearchTuning};
use cartog_registry::ProjectRow;

use super::search::{assemble_into, printable_all, push_project_heading, push_search_all_tail};
use crate::types::*;
use crate::*;
use cartog_core::printable;

/// Results per project when the caller names no limit.
pub(crate) const SEMANTIC_LIMIT: u32 = 3;

/// Snippet lines repeated in the text block.
const PREVIEW_LINES: usize = 3;

pub(crate) struct SemanticAsk<'a> {
    pub(crate) query: &'a str,
    pub(crate) kind: KindFilter,
    pub(crate) limit: u32,
}

/// Blocking: holds only the provider lock, and only while embedding the query.
pub(crate) fn search_all_semantic(
    ask: &SemanticAsk<'_>,
    provider: &Mutex<Box<dyn EmbeddingProvider>>,
    candidates: Vec<ProjectRow>,
    skipped: Vec<String>,
) -> Result<CallToolResult, McpError> {
    let queried = candidates.len();
    let embedded = if candidates.is_empty() {
        None
    } else {
        let mut provider = provider.lock().map_err(|_| {
            mcp_err("internal error: embedding provider lock poisoned (server restart required)")
        })?;
        Some(embed_query_once(provider.as_mut(), ask.query))
    };
    let (embedding, note) = match embedded {
        Some(Ok(embedding)) => (Some(embedding), None),
        Some(Err(e)) => (None, Some(unembedded_note(&e))),
        None => (None, None),
    };

    let question = FanoutQuery {
        text: ask.query,
        embedding: embedding.as_ref(),
        limit: ask.limit,
        kind: ask.kind.clone(),
        tuning: SearchTuning::default(),
        searcher: "this server",
    };
    let mut found = Vec::new();
    let mut unreadable = Vec::new();
    for row in candidates {
        match search_project(&row.db_path, &row.root, &question) {
            Ok(answer) => found.push((row, answer)),
            Err(e) => unreadable.push(format!("{}: {}", row.display_name(), e.root_cause())),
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
    let base = SearchAllResult {
        semantic: true,
        order: Some(order_note(embedding.is_some()).to_string()),
        note: note.or(unmatched),
        more_projects: ranked.more.len(),
        more_project_names: ranked
            .more
            .iter()
            .take(cartog_rag::fanout::SHOWN_PROJECTS)
            .map(|row| row.display_name().to_string())
            .collect(),
        ..Default::default()
    };
    let projects = ranked
        .shown
        .into_iter()
        .map(|(row, mut answer)| {
            if mcp_compact() {
                answer.results.iter_mut().for_each(|r| r.snippet_in_place());
            }
            ProjectMatches {
                name: row.display_name().to_string(),
                root: row.root.display().to_string(),
                db_path: row.db_path.display().to_string(),
                description: row.description.as_ref().map(|d| d.text.clone()),
                description_source: row
                    .description
                    .as_ref()
                    .map(|d| d.source.as_str().to_string()),
                results: answer.results,
                vector_distance: answer.distance,
                keyword_only: answer.keyword_only,
                ..Default::default()
            }
        })
        .collect();

    let result = assemble_into(base, projects, unreadable, skipped, queried);
    let text = clamp_text(render_semantic(&result, ask.query), mcp_max_bytes());
    let structured = serde_json::to_value(&result).ok();
    Ok(success_result(text, structured))
}

pub(crate) fn render_semantic(result: &SearchAllResult, query: &str) -> String {
    let searched = result
        .queried
        .saturating_sub(result.unreadable.len() + result.unreadable_omitted);
    let mut out = if result.queried == 0 {
        format!(
            "No other indexed project was eligible to search for '{query}'. Check \
             `cartog_list_projects`: another project must be indexed, not this one, not \
             missing, and within any `under`/`lang` given.\n"
        )
    } else if searched == 0 {
        format!(
            "No project could be searched for '{query}' — none of the {} candidate(s) could \
             be read.\n",
            result.queried
        )
    } else if result.projects.is_empty() && result.omitted_by_budget > 0 {
        format!("Matches for '{query}' were found, but none fits the response budget.\n")
    } else if result.projects.is_empty() {
        format!("No matches for '{query}' in {searched} other project(s).\n")
    } else {
        format!(
            "Matches for '{query}' in {} of {searched} searched project(s). {}\n",
            result.projects.len() + result.more_projects + result.omitted_by_budget,
            result.order.as_deref().unwrap_or_default(),
        )
    };
    if let Some(note) = &result.note {
        out.push_str(note);
        out.push('\n');
    }
    for p in &result.projects {
        push_project_heading(&mut out, p);
        if let Some(why) = &p.keyword_only {
            out.push_str(&format!("  keyword-only: {}\n", printable(why)));
        }
        for r in &p.results {
            let s = &r.symbol;
            out.push_str(&format!(
                "  {} {} — {}:{}\n",
                s.kind,
                printable(&s.name),
                printable(&s.file_path),
                s.start_line
            ));
            for line in r.content.iter().flat_map(|c| c.lines().take(PREVIEW_LINES)) {
                out.push_str(&format!("      {}\n", printable(line)));
            }
        }
        out.push_str(&format!("  project: {}\n", printable(&p.root)));
    }
    if result.more_projects > 0 {
        out.push_str(&format!(
            "\n{} more project(s) had weaker or keyword-only matches: {}. Narrow with `under` \
             or `lang` to see them.\n",
            result.more_projects,
            cartog_registry::name_some(
                &printable_all(&result.more_project_names),
                result.more_projects,
                cartog_rag::fanout::SHOWN_PROJECTS
            ),
        ));
    }
    push_search_all_tail(&mut out, result);
    out
}
