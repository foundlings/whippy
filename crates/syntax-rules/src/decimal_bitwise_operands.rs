use ra_ap_syntax::{AstNode, AstToken, SyntaxNode, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::decimal_bitwise_operands",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub fn check(node: &SyntaxNode) -> impl Iterator<Item = Candidate> + use<> {
    ast::BinExpr::cast(node.clone())
        .filter(|binary| {
            matches!(binary.op_kind(),
                Some(ast::BinaryOp::ArithOp(op) | ast::BinaryOp::Assignment { op: Some(op) })
                if matches!(op, ast::ArithOp::BitAnd | ast::ArithOp::BitOr | ast::ArithOp::BitXor))
        })
        .into_iter()
        .flat_map(|binary| [binary.lhs(), binary.rhs()])
        .flatten()
        .filter_map(decimal_operand)
}

fn decimal_operand(mut expression: ast::Expr) -> Option<Candidate> {
    loop {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only explicit operand wrappers preserve an integer literal mask"
        )]
        let next = match expression {
            ast::Expr::ParenExpr(paren) => paren.expr()?,
            ast::Expr::BlockExpr(block) if block.const_token().is_none() => {
                block.stmt_list()?.tail_expr()?
            },
            ast::Expr::CastExpr(cast) => cast.expr()?,
            ast::Expr::RefExpr(reference) => reference.expr()?,
            ast::Expr::PrefixExpr(prefix) => prefix.expr()?,
            ast::Expr::Literal(literal) => {
                let ast::LiteralKind::IntNumber(number) = literal.kind() else {
                    return None;
                };
                if number.radix() != ast::Radix::Decimal {
                    return None;
                }
                let Ok(value) = number.value() else {
                    return None;
                };
                let exempt =
                    value < 10 || value.is_power_of_two() || (value & (value.wrapping_add(1))) == 0;
                return (!exempt).then_some(Candidate {
                    lint: &LINT,
                    range: number.syntax().text_range(),
                    message: "using decimal literal for bitwise operation",
                });
            },
            _ => return None,
        };
        expression = next;
    }
}

#[cfg(test)]
#[path = "tests/decimal_bitwise_operands.rs"]
mod tests;
