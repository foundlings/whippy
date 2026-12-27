use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_unwrap_or",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct MapFallback {
    pub range: TextRange,
    expression: TextRange,
}

/// The written method on the other side of any grouping parentheses.
fn mapped(mut receiver: ast::Expr) -> Option<ast::MethodCallExpr> {
    while let ast::Expr::ParenExpr(paren) = receiver {
        receiver = paren.expr()?;
    }
    let ast::Expr::MethodCallExpr(call) = receiver else {
        return None;
    };
    (call.name_ref()?.text() == "map" && call.arg_list()?.args().count() == 1).then_some(call)
}

impl MapFallback {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if !matches!(call.name_ref()?.text(), "unwrap_or" | "unwrap_or_else")
            || call.arg_list()?.args().count() != 1
        {
            return None;
        }
        mapped(call.receiver()?)?;
        Some(Self {
            range: code_range(node),
            expression: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.expression, Want::MapFallback)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "called map followed by an explicit fallback on an Option or Result",
            })
    }
}
