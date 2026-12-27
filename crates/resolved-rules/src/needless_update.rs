//! An update base contributes nothing when all fields were supplied.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_update",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Update {
    pub range: TextRange,
    record: TextRange,
}

impl Update {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let record = ast::RecordExpr::cast(node.clone())?;
        let list = record.record_expr_field_list()?;
        let base = list.spread()?;
        if list.fields().any(|field| field.attrs().next().is_some()) {
            return None;
        }
        Some(Self {
            range: base.syntax().text_range(),
            record: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.record, Want::CompleteUpdate)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "struct update has no effect because all fields are already specified",
        })
    }
}
