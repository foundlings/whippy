//! Braces are unnecessary when the constructor resolves to a unit variant.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unneeded_struct_pattern",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub struct BracedVariant {
    pub range: TextRange,
    pattern: Span,
}

impl BracedVariant {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::RecordPat::can_cast(node.kind()) {
            return None;
        }
        let pat = ast::RecordPat::cast(node.clone())?;
        let path = pat.path()?;
        let fields = pat.record_pat_field_list()?;
        let end = fields.r_curly_token()?.text_range().end();
        if fields.fields().next().is_some() {
            return None;
        }
        let range = TextRange::new(path.syntax().text_range().end(), end);
        Some(Self {
            range,
            pattern: Span {
                start: node.text_range().start().into(),
                end: node.text_range().end().into(),
            },
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.pattern,
            want: Want::UnitVariantPattern,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Ask { span, want } = self.question();
        matches!(facts.answer(span, want), Some(Answer::Holds(true))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "struct pattern is not needed for a unit variant",
        })
    }
}

#[cfg(test)]
#[path = "tests/unneeded_struct_pattern.rs"]
mod tests;
