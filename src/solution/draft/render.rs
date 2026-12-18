use super::{ClaimDraft, DraftContext};
use crate::{
    git::{Error, Result},
    record,
};

fn prose(field: &str, value: &str, optional: bool) -> Result<String> {
    let value = value.replace("\r\n", "\n");
    let text = value.trim();
    if text.is_empty() && !optional {
        return Err(Error(format!("draft {field} is required")));
    }
    if value.chars().any(|c| {
        (c.is_control() && !matches!(c, '\n' | '\t'))
            || matches!(c, '\u{feff}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
    }) {
        return Err(Error(format!("draft {field} contains a control character")));
    }
    let structural = |line: &str| {
        let line = line.trim();
        line.starts_with('#')
            || line.starts_with("\u{60}\u{60}\u{60}")
            || line.starts_with("~~~")
            || (!line.is_empty()
                && ['-', '=', '*', '_']
                    .into_iter()
                    .any(|mark| line.chars().all(|c| c == mark || c == ' ')))
    };
    let html = |text: &str| {
        text.split('<').skip(1).any(|tag| {
            tag.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
        })
    };
    if text.lines().any(structural) || html(text) {
        return Err(Error(format!(
            "draft {field} cannot contain headings, fences, or raw HTML"
        )));
    }
    Ok(text.into())
}

pub(super) fn markdown(draft: &ClaimDraft, context: Option<&DraftContext>) -> Result<String> {
    let title = prose("title", &draft.title, false)?;
    if draft.title.chars().any(char::is_control) {
        return Err(Error("draft title must be a single line".into()));
    }
    let statement = prose("statement", &draft.statement, false)?;
    let mut markdown = format!(
        "---\nid: {}\nkind: claim\nstatus: draft\ntitle: {title}\n---\n\n## Statement\n\n{statement}\n",
        draft.id,
    );
    for (heading, value, optional) in [
        ("Quantifier", draft.quantifier.as_str(), false),
        ("Scope", &draft.scope, false),
        ("Criterion", &draft.criterion, false),
        ("Assumptions", &draft.assumptions, true),
    ] {
        let value = prose(heading, value, optional)?;
        markdown.push_str(&format!("\n## {heading}\n\n{value}\n"));
    }
    if let Some(context) = context {
        markdown
            .push_str("\n## Frozen sample context\n\nSource reference for drafting.\n\n~~~json\n");
        markdown.push_str(&serde_json::to_string(context)?);
        markdown.push_str("\n~~~\n");
    }
    if markdown.len() as u64 > crate::solution::source::PREVIEW_LIMIT {
        return Err(Error(
            "draft Markdown exceeds the 4 MiB document preview limit".into(),
        ));
    }
    let parsed = record::parse("claims", &draft.id, &markdown).map_err(Error)?;
    if parsed.fields.len() != 4
        || parsed.fields.get("title") != Some(&title)
        || parsed.statement().as_deref() != Some(statement.as_str())
        || parsed.status() != Some("draft")
    {
        return Err(Error(
            "draft does not round-trip through the record parser".into(),
        ));
    }
    Ok(markdown)
}
