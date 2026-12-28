use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unit_return_expecting_ord",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};
pub struct Site {
    pub range: TextRange,
    output: TextRange,
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "sort_by_key" {
            return None;
        }
        let callback = call.arg_list()?.args().next()?;
        let ast::Expr::ClosureExpr(closure) = callback else {
            return None;
        };
        let output = closure.body()?.syntax().text_range();
        Some(Self {
            range: closure.syntax().text_range(),
            output,
        })
    }
    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.output.start().into(),
                end: self.output.end().into(),
            },
            want: Want::Unit,
        }
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask().span, Want::Unit) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "this closure returns unit where an ordered key is expected",
            },
        )
    }
}
#[cfg(test)]
#[path = "tests/unit_return_expecting_ord.rs"]
mod tests;
