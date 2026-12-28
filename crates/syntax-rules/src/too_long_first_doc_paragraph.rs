use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

use crate::doc_markup::{self, Markup, Role};
use crate::documentation::Form;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::too_long_first_doc_paragraph",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode, markup: &Markup<'_>) -> Option<Candidate> {
    let item = ast::Item::cast(node.clone())?;
    if !matches!(
        item,
        ast::Item::Static(_)
            | ast::Item::Const(_)
            | ast::Item::Fn(_)
            | ast::Item::MacroDef(_)
            | ast::Item::Module(_)
            | ast::Item::TypeAlias(_)
            | ast::Item::Enum(_)
            | ast::Item::Struct(_)
            | ast::Item::Union(_)
            | ast::Item::Trait(_)
    ) || !public(&item)
        || node.ancestors().skip(1).any(|ancestor| {
            ast::Item::cast(ancestor)
                .is_some_and(|outer| !matches!(outer, ast::Item::Module(_)) || !public(&outer))
        })
        || markup.lines.iter().any(|line| line.form != Form::Line)
    {
        return None;
    }

    let first = markup.lines.first()?.fragment.start();
    let mut previous = None;
    let mut last = None;
    let mut count: usize = 0;
    for (line, role) in markup.lines.iter().zip(&markup.roles) {
        let text = line.text.trim();
        if text.is_empty() {
            if previous.is_some() {
                last = Some(line.fragment.start());
                break;
            }
            continue;
        }
        if *role != Role::Prose
            || doc_markup::heading(text).is_some()
            || doc_markup::list_item(text).is_some()
            || doc_markup::definition(text).is_some()
            || matches!(text, "---" | "===")
            || text.contains(['<', '>', '|', '&', '\\'])
        {
            return None;
        }
        count = count.saturating_add(rendered_len(text));
        if previous.is_some() {
            count = count.saturating_add(1);
        }
        previous = Some(line.fragment.start());
        last = previous;
    }
    let last = last.filter(|last| *last > first)?;
    (count > 200).then_some(Candidate {
        lint: &LINT,
        range: TextRange::new(first, last),
        message: "first doc comment paragraph is too long",
    })
}

fn public(item: &ast::Item) -> bool {
    item.syntax()
        .children()
        .find_map(ast::Visibility::cast)
        .is_some_and(|visibility| visibility.syntax().text() == "pub")
}

fn rendered_len(text: &str) -> usize {
    let mut remaining = text;
    let mut count = 0usize;
    while let Some((prefix, rest)) = remaining.split_once('[') {
        let Some((label, suffix)) = rest.split_once(']') else {
            break;
        };
        count = count
            .saturating_add(visible_len(prefix))
            .saturating_add(visible_len(label));
        remaining = if let Some(destination) = suffix.strip_prefix('(') {
            destination.split_once(')').map_or(suffix, |(_, tail)| tail)
        } else if let Some(reference) = suffix.strip_prefix('[') {
            reference.split_once(']').map_or(suffix, |(_, tail)| tail)
        } else {
            suffix
        };
    }
    count.saturating_add(visible_len(remaining))
}

fn visible_len(text: &str) -> usize {
    text.chars()
        .filter(|ch| !matches!(ch, '`' | '*' | '~'))
        .count()
}

#[cfg(test)]
#[path = "tests/too_long_first_doc_paragraph.rs"]
mod tests;
