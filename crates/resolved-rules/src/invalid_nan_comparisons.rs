use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "invalid_nan_comparisons",
    groups: &[],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Comparison {
    pub range: TextRange,
    first: TextRange,
    second: Option<TextRange>,
}

impl Comparison {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::BinExpr::can_cast(node.kind()) {
            return None;
        }
        let compare = ast::BinExpr::cast(node.clone())?;
        if !matches!(compare.op_kind()?, ast::BinaryOp::CmpOp(_)) {
            return None;
        }
        let mut operands = [compare.lhs()?, compare.rhs()?]
            .into_iter()
            .filter_map(nan_operand);
        Some(Self {
            range: compare.syntax().text_range(),
            first: operands.next()?,
            second: operands.next(),
        })
    }

    pub fn asks(self) -> impl Iterator<Item = Ask> {
        std::iter::once(self.first)
            .chain(self.second)
            .map(|span| crate::ask(span, Want::PrimitiveNanConstant))
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        self.asks()
            .any(|ask| facts.holds(ask.span, ask.want))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "invalid comparison with a NaN value",
            })
    }
}

fn nan_operand(mut expression: ast::Expr) -> Option<TextRange> {
    loop {
        match expression {
            ast::Expr::ParenExpr(paren) => expression = paren.expr()?,
            ast::Expr::RefExpr(reference) if reference.raw_token().is_none() => {
                expression = reference.expr()?;
            },
            ast::Expr::PathExpr(path) => {
                return (path.path()?.segment()?.name_ref()?.text() == "NAN")
                    .then(|| path.syntax().text_range());
            },
            _ => return None,
        }
    }
}

#[cfg(test)]
#[path = "tests/invalid_nan_comparisons.rs"]
mod tests;
