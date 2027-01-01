//! Wildcard error patterns whose arm always panics.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::match_wild_err_arm",
    groups: &["clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
    binding: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let arm = ast::MatchArm::cast(node.clone())?;
        let pattern = arm.pat()?;
        let text = pattern.syntax().text().to_string();
        let inner = text.strip_prefix("Err(")?.strip_suffix(')')?.trim();
        let binding = if inner == "_" {
            "_".to_owned()
        } else if inner.starts_with('_')
            && inner.chars().skip(1).all(|character| character == '_' || character.is_alphanumeric())
            && inner.chars().count() > 1
        {
            inner.to_owned()
        } else {
            return None;
        };
        if arm.syntax().ancestors().any(|ancestor| {
            ast::MacroCall::can_cast(ancestor.kind())
        }) {
            return None;
        }
        let range = pattern.syntax().text_range();
        Some(Self {
            range,
            question: crate::ask(arm.syntax().text_range(), Want::WildErrorPanic),
            binding,
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange { self.range }

    #[must_use]
    pub const fn ask(&self) -> Ask { self.question }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        if !matches!(facts.answer(self.question.span, Want::WildErrorPanic), Some(Answer::Holds(true))) {
            return None;
        }
        Some((Candidate {
            lint: &LINT,
            range: self.range,
            message: "wildcard matches all errors",
        }, format!("`Err({})` matches all errors", self.binding)))
    }
}

#[cfg(test)]
#[path = "tests/match_wild_err_arm.rs"]
mod tests;
