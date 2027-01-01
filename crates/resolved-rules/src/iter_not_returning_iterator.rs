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
    name: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let method = ast::Fn::cast(node.clone())?;
        let name = match method.name()?.text() {
            "iter" => "iter",
            "iter_mut" => "iter_mut",
            _ => return None,
        };
        let range = method.syntax().text_range();
        Some(Self {
            range: signature_range(&method, range),
            name,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::NonIteratorReturn)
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
            message: if self.name == "iter" {
                "this method is named `iter` but its return type does not implement `Iterator`"
            } else {
                "this method is named `iter_mut` but its return type does not implement `Iterator`"
            },
        })
    }
}

fn signature_range(method: &ast::Fn, whole: TextRange) -> TextRange {
    let end = method.body().map_or_else(
        || whole.end(),
        |body| body.syntax().text_range().start(),
    );
    TextRange::new(whole.start(), end)
}

#[cfg(test)]
#[path = "tests/iter_not_returning_iterator.rs"]
mod tests;
