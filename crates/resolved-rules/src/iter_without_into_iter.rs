//! Detect borrowed iterator methods without matching borrowed iteration support.
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_without_into_iter",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    name: String,
    borrowed_type: String,
}

impl Site {
    #[must_use]
    pub fn lower(implementation: &ast::Impl, method: &ast::Fn) -> Option<Self> {
        let name = method.name()?.text().to_string();
        if name != "iter" && name != "iter_mut" {
            return None;
        }
        let self_type = implementation.self_ty()?.syntax().text().to_string();
        let prefix = if name == "iter_mut" { "&mut " } else { "&" };
        Some(Self {
            range: method.syntax().text_range(),
            name,
            borrowed_type: format!("{prefix}{self_type}"),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::IterWithoutIntoIter)
    }

    #[must_use]
    pub fn message(&self) -> String {
        format!("`{}` method without an `IntoIterator` impl for `{}`", self.name, self.borrowed_type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(facts.answer(self.ask().span, Want::IterWithoutIntoIter), Some(Answer::Holds(true))) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "borrowed iterator method without matching IntoIterator support",
        })
    }
}

#[cfg(test)]
#[path = "tests/iter_without_into_iter.rs"]
mod tests;
