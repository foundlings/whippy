//! Redundant record rest patterns in locally defined types.
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_rest_pattern",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    pub edit: crate::SourceEdit,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let pattern = ast::RecordPat::cast(node.clone())?;
        if node.ancestors().any(|ancestor| {
            matches!(
                ancestor.kind(),
                SyntaxKind::MACRO_CALL | SyntaxKind::MACRO_DEF | SyntaxKind::MACRO_RULES
            )
        }) {
            return None;
        }
        let rest = pattern.record_pat_field_list()?.rest_pat()?;
        let range = node.text_range();
        Some(Self {
            range,
            edit: crate::SourceEdit {
                range: rest.syntax().text_range(),
                replacement: String::new(),
            },
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::RedundantRecordRest)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.ask().span, Want::RedundantRecordRest)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "unnecessary rest pattern (`..`)",
            })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_rest_pattern.rs"]
mod tests;
