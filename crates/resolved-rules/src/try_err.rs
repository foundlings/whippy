use crate::SourceEdit;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::try_err",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    operand: String,
    error: String,
    returned: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::TryExpr::cast(node.clone())?;
        let operand = expression.expr()?;
        let ast::Expr::CallExpr(call) = operand else {
            return None;
        };
        let definition = crate::definition::call(&call)?;
        if !matches!(definition, whippy_evidence::Definition::Method {
            owner: whippy_evidence::Owner::Inherent {
                origin: whippy_evidence::Origin::Builtin,
                path,
            },
            name,
        } if path == "result::Result" && name == "Err") {
            return None;
        }
        let error = call.arg_list()?.args().next()?.to_string();
        let returned = node
            .parent()
            .is_some_and(|parent| ast::ReturnExpr::cast(parent).is_some());
        Some(Self {
            range: node.text_range(),
            operand: call.to_string(),
            error,
            returned,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::TryErr,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let Answer::TryErr(Some(evidence)) = facts.answer(self.question().span, Want::TryErr)? else {
            return None;
        };
        let prefix = if self.returned { "" } else { "return " };
        let (open, close) = match evidence.shape {
            whippy_evidence::ErrorShape::Result => ("", ""),
            whippy_evidence::ErrorShape::Poll => ("Poll::Ready(", ")"),
            whippy_evidence::ErrorShape::PollOption => ("Poll::Ready(Some(", "))"),
        };
        let operand = if evidence.convert {
            format!("Err({}.into())", self.error)
        } else {
            self.operand.clone()
        };
        Some((
            Candidate { lint: &LINT, range: self.range, message: "returning an `Err(_)` with the `?` operator" },
            SourceEdit { range: self.range, replacement: format!("{prefix}{open}{operand}{close}") },
        ))
    }
}
