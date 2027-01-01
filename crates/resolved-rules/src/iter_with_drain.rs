//! Detect full drains of owned standard vectors.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, DrainSequence, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_with_drain",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    edit_range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "drain" || call.arg_list()?.args().count() != 1 {
            return None;
        }
        let receiver = call.receiver()?;
        if matches!(&receiver, ast::Expr::FieldExpr(_)) {
            return None;
        }
        let edit_range = TextRange::new(
            call.name_ref()?.syntax().text_range().start(),
            call.syntax().text_range().end(),
        );
        Some(Self {
            range: call.syntax().text_range(),
            edit_range,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::FullDrain)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let sequence = match facts.answer(self.question().span, Want::FullDrain)? {
            Answer::FullDrain(Some(sequence)) => sequence,
            _ => return None,
        };
        let (message, replacement) = match sequence {
            DrainSequence::Vec => ("`drain(..)` used on a `Vec`", "into_iter()"),
            DrainSequence::VecDeque => ("`drain(..)` used on a `VecDeque`", "into_iter()"),
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.edit_range,
                message,
            },
            crate::SourceEdit {
                range: self.edit_range,
                replacement: replacement.to_owned(),
            },
        ))
    }
}
