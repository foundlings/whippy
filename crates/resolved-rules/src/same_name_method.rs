//! Reports inherent methods whose names conflict with implemented trait methods.
use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::same_name_method",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

fn method_range(function: &ast::Fn) -> TextRange {
    let range = function.syntax().text_range();
    function.body().map_or(range, |body| {
        let body_start = body.syntax().text_range().start();
        let end = function
            .syntax()
            .children_with_tokens()
            .take_while(|child| child.text_range().end() <= body_start)
            .filter(|child| {
                child
                    .as_token()
                    .is_none_or(|token| !token.kind().is_trivia())
            })
            .map(|child| child.text_range().end())
            .last()
            .unwrap_or(body_start);
        TextRange::new(range.start(), end)
    })
}

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    query: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let implementation = function
            .syntax()
            .parent()
            .and_then(ast::AssocItemList::cast)?
            .syntax()
            .parent()
            .and_then(ast::Impl::cast)?;
        if implementation.trait_().is_some() || function.name().is_none() {
            return None;
        }
        Some(Self {
            range: method_range(&function),
            query: function.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> whippy_evidence::Ask {
        ask(self.query, Want::SameNameMethod)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> impl Iterator<Item = Candidate> + '_ {
        let conflicts = match facts.answer(crate::span(self.query), Want::SameNameMethod) {
            Some(Answer::TraitMethodConflicts(count)) => *count,
            _ => 0,
        };
        std::iter::repeat_with(|| Candidate {
            lint: &LINT,
            range: self.range,
            message: "method's name is the same as an existing method in a trait",
        })
        .take(conflicts)
    }
}

#[cfg(test)]
#[path = "tests/same_name_method.rs"]
mod tests;
