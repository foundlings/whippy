use ra_ap_syntax::{AstNode, AstToken, SyntaxKind, SyntaxNode, SyntaxToken, TextRange, TextSize, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::four_forward_slashes",
    groups: &["clippy::suspicious", "clippy::all"],
    default: Level::Warn,
};

pub struct MarkedItem {
    pub candidate: Candidate,
    pub line_start: TextSize,
}

fn four(token: &SyntaxToken) -> bool {
    token.kind() == SyntaxKind::COMMENT
        && token
            .text()
            .strip_prefix("////")
            .is_some_and(|rest| !rest.starts_with('/'))
}

#[must_use]
pub fn check(node: &SyntaxNode, source: &str) -> Option<MarkedItem> {
    if !ast::Item::can_cast(node.kind()) || node.kind() == SyntaxKind::MACRO_CALL {
        return None;
    }
    let start = crate::item_span(node)?.start();
    let attached: Vec<_> = node
        .children_with_tokens()
        .take_while(|element| element.text_range().start() < start)
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| token.kind() == SyntaxKind::COMMENT)
        .collect();
    let preceding =
        std::iter::successors(node.first_token()?.prev_token(), SyntaxToken::prev_token)
            .take_while(|token| {
                token.kind().is_trivia() || ast::AnyComment::can_cast(token.kind())
            });
    let line = attached
        .into_iter()
        .rev()
        .chain(preceding)
        .take_while(|token| !token.text().starts_with("/*"))
        .filter(four)
        .filter_map(|token| line_start(&token, source))
        .last()?;
    Some(MarkedItem {
        candidate: Candidate {
            lint: &LINT,
            range: TextRange::empty(start),
            message: "this item has comments with 4 forward slashes (`////`). These look like doc comments, but they aren't",
        },
        line_start: line,
    })
}

fn line_start(token: &SyntaxToken, source: &str) -> Option<TextSize> {
    let prefix = source.get(..usize::from(token.text_range().start()))?;
    let start = prefix
        .rfind('\n')
        .map_or(0, |offset| offset.saturating_add(1));
    if !prefix.get(start..)?.trim().is_empty() {
        return None;
    }
    Some(TextSize::of(prefix.get(..start)?))
}

#[cfg(test)]
#[path = "tests/four_forward_slashes.rs"]
mod tests;
