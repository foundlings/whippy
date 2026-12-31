use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "invalid_nan_comparisons",
    groups: &[],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Comparison {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let compare = ast::BinExpr::cast(node.clone())?;
        if !matches!(compare.op_kind()?, ast::BinaryOp::CmpOp(_)) {
            return None;
        }
        let left = compare.lhs()?;
        let right = compare.rhs()?;
        if !path_operand(left.clone()) && !path_operand(right.clone()) {
            return None;
        }
        Some(Self {
            range: compare.syntax().text_range(),
            left: left.syntax().text_range(),
            right: right.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 2] {
        [
            crate::ask(self.left, Want::PrimitiveNanConstant),
            crate::ask(self.right, Want::PrimitiveNanConstant),
        ]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let [left, right] = self.asks();
        (facts.holds(left.span, left.want) || facts.holds(right.span, right.want)).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "invalid comparison with a NaN value",
            },
        )
    }
}

fn path_operand(mut expression: ast::Expr) -> bool {
    loop {
        match expression {
            ast::Expr::ParenExpr(paren) => {
                let Some(inner) = paren.expr() else {
                    return false;
                };
                expression = inner;
            },
            ast::Expr::RefExpr(reference) => {
                if reference.raw_token().is_some() {
                    return false;
                }
                let Some(inner) = reference.expr() else {
                    return false;
                };
                expression = inner;
            },
            ast::Expr::PathExpr(_) => return true,
            _ => return false,
        }
    }
}

#[cfg(test)]
#[path = "tests/invalid_nan_comparisons.rs"]
mod tests;
