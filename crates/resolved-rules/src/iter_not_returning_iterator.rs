//! Detect iterator-named methods whose declared return type is not an iterator.
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_not_returning_iterator",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    message: &'static str,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let method = ast::Fn::cast(node.clone())?;
        let message = match method.name()?.text() {
            "iter" => {
                "this method is named `iter` but its return type does not implement `Iterator`"
            },
            "iter_mut" => {
                "this method is named `iter_mut` but its return type does not implement `Iterator`"
            },
            _ => return None,
        };
        method.param_list()?.self_param()?;
        let owner = ast::AssocItemList::cast(node.parent()?)?
            .syntax()
            .parent()?;
        if ast::Impl::cast(owner).is_some_and(|imp| imp.trait_().is_some()) {
            return None;
        }
        let whole = crate::code_range(node);
        let end = if let Some(body) = method.body() {
            body.syntax()
                .siblings_with_tokens(ra_ap_syntax::Direction::Prev)
                .skip(1)
                .find(|part| !part.kind().is_trivia())?
                .text_range()
                .end()
        } else {
            whole.end()
        };
        Some(Self {
            range: TextRange::new(whole.start(), end),
            message,
            question: crate::ask(node.text_range(), Want::NonIteratorReturn),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(
            facts.answer(self.ask().span, Want::NonIteratorReturn),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: self.message,
        })
    }
}

#[cfg(test)]
#[path = "tests/iter_not_returning_iterator.rs"]
mod tests;
