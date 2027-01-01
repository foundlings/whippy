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
        let dots = match node.kind() {
            SyntaxKind::RECORD_PAT => ast::RecordPat::cast(node.clone())?
                .record_pat_field_list()?
                .rest_pat()?
                .syntax()
                .text_range(),
            SyntaxKind::RECORD_EXPR => {
                let fields = ast::RecordExpr::cast(node.clone())?.record_expr_field_list()?;
                let dots = fields.dotdot_token()?;
                if fields.spread().is_some() {
                    return None;
                }
                let assignment = ast::BinExpr::cast(node.parent()?)?;
                if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None })
                    || assignment.lhs()?.syntax() != node
                {
                    return None;
                }
                dots.text_range()
            },
            _ => return None,
        };
        let range = node.text_range();
        Some(Self {
            range,
            edit: crate::SourceEdit {
                range: dots,
                replacement: String::new(),
            },
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::RecordFields)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.ask().span, Want::RecordFields),
            Some(whippy_evidence::Answer::RecordFields(
                whippy_evidence::RecordFields::CompleteStruct
                    | whippy_evidence::RecordFields::CompleteOther
            ))
        )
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
