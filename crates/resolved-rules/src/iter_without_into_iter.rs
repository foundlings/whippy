//! Detect borrowed iterator methods without matching borrowed iteration support.
use ra_ap_syntax::{AstNode, TextRange, ast::HasName, ast};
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
    name: &'static str,
    borrowed_type: String,
}

impl Site {
    #[must_use]
    pub fn lower(implementation: &ast::Impl, method: &ast::Fn) -> Option<Self> {
        let (name, prefix) = match method.name()?.text() {
            "iter" => ("iter", "&"),
            "iter_mut" => ("iter_mut", "&mut "),
            _ => return None,
        };
        let receiver = method.param_list()?.self_param()?;
        receiver.amp_token()?;
        if receiver.colon_token().is_some()
            || receiver.mut_token().is_some() != (name == "iter_mut")
        {
            return None;
        }
        let self_type = implementation.self_ty()?;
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
        format!(
            "`{}` method without an `IntoIterator` impl for `{}`",
            self.name, self.borrowed_type
        )
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(
            facts.answer(self.ask().span, Want::IterWithoutIntoIter),
            Some(Answer::Holds(true))
        ) {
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
