use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unit_arg",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};
pub struct Site {
    pub range: TextRange,
    value: TextRange,
}
impl Site {
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Vec<Self> {
        let arguments = if let Some(call) = ast::CallExpr::cast(node.clone()) {
            call.arg_list()
                .into_iter()
                .flat_map(|list| list.args())
                .collect::<Vec<_>>()
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            call.arg_list()
                .into_iter()
                .flat_map(|list| list.args())
                .collect::<Vec<_>>()
        } else {
            return Vec::new();
        };
        arguments
            .into_iter()
            .filter_map(|argument| {
                if argument.syntax().text() == "()"
                    || matches!(
                        argument,
                        ast::Expr::PathExpr(_) | ast::Expr::TryExpr(_)
                    )
                {
                    return None;
                }
                Some(Self {
                    range: node.text_range(),
                    value: argument.syntax().text_range(),
                })
            })
            .collect()
    }
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.value.start().into(),
                end: self.value.end().into(),
            },
            want: Want::Unit,
        }
    }
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask().span, Want::Unit) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "passing a unit value to a function",
            },
        )
    }
}
#[cfg(test)]
#[path = "tests/unit_arg.rs"]
mod tests;
