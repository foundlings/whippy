use crate::written_msrv::Msrv;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unchecked_time_subtraction",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    method: Option<TextRange>,
    written_msrv: Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (left, right, method) = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Sub) {
                return None;
            }
            (
                binary.lhs()?.syntax().text_range(),
                binary.rhs()?.syntax().text_range(),
                None,
            )
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if call.name_ref()?.text() != "sub" {
                return None;
            }
            let mut arguments = call.arg_list()?.args();
            let right = arguments.next()?.syntax().text_range();
            if arguments.next().is_some() {
                return None;
            }
            (
                call.receiver()?.syntax().text_range(),
                right,
                Some(node.text_range()),
            )
        } else {
            return None;
        };
        Some(Self {
            range: node.text_range(),
            left,
            right,
            method,
            written_msrv: crate::written_msrv::inherited(node)?,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let mut asks = vec![
            ask(self.left, Want::Type),
            ask(self.right, Want::Type),
            ask(self.left, Want::TimeDurationNanoseconds),
            ask(self.right, Want::TimeDurationNanoseconds),
        ];
        if let Some(method) = self.method {
            asks.push(ask(method, Want::StandardSubMethod));
        }
        asks
    }

    #[must_use]
    pub fn check(
        &self,
        _facts: &Facts,
        _configured_msrv: Option<&str>,
        _manifest_msrv: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let _ = self.written_msrv;
        None
    }
}

fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want,
    }
}

#[cfg(test)]
#[path = "tests/unchecked_time_subtraction.rs"]
mod tests;
