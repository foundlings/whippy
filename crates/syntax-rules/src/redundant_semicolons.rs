//! Empty statements are direct tokens of a statement list. A terminator
//! belongs to the statement or item it ends.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "redundant_semicolons",
    groups: &["unused"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
    if !ast::StmtList::can_cast(node.kind()) {
        return;
    }
    let mut group: Option<TextRange> = None;
    for child in node.children_with_tokens() {
        if child.kind().is_trivia() {
            continue;
        }
        if child.kind() == SyntaxKind::SEMICOLON {
            let range = child.text_range();
            group = Some(group.map_or(range, |prior| prior.cover(range)));
        } else if let Some(range) = group.take() {
            candidates.push(Candidate {
                lint: &LINT,
                range,
                message: if range.len() == 1.into() {
                    "unnecessary trailing semicolon"
                } else {
                    "unnecessary trailing semicolons"
                },
            });
        }
    }
}

#[cfg(test)]
#[path = "tests/redundant_semicolons.rs"]
mod tests;
