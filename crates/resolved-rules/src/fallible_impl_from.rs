//! From implementations whose body can fail.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fallible_impl_from",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let implementation = ast::Impl::cast(node.clone())?;
        implementation.trait_()?;
        implementation.assoc_item_list()?.assoc_items().find(|item| matches!(item,ast::AssocItem::Fn(f) if f.name().is_some_and(|name|name.text()=="from")))?;
        let range = crate::code_range(implementation.syntax());
        Some(Self {
            range,
            question: crate::ask(node.text_range(), Want::FallibleFrom),
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question.span, Want::FallibleFrom),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "consider implementing `TryFrom` instead",
        })
    }
}

#[cfg(test)]
#[path = "tests/fallible_impl_from.rs"]
mod tests;
