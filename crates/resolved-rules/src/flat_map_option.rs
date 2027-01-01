use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::flat_map_option",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let name = call.name_ref()?;
        if name.text() != "flat_map" {
            return None;
        }
        Some(Self {
            range: name.syntax().text_range(),
            question: crate::ask(call.syntax().text_range(), Want::OptionMapper),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(self.question.span, Want::OptionMapper),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message: "used `flat_map` where `filter_map` could be used instead",
            },
            crate::SourceEdit {
                range: self.range,
                replacement: "filter_map".to_owned(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/flat_map_option.rs"]
mod tests;
