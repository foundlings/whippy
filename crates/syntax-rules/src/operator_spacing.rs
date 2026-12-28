//! Written binary operators immediately followed by a unary operator.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};

pub struct AdjacentOperators {
    pub(crate) binary: ast::BinaryOp,
    pub(crate) unary: ast::UnaryOp,
    pub(crate) range: TextRange,
    pub(crate) space_after_unary: bool,
}

impl AdjacentOperators {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::BinExpr::cast(node.clone())?;
        let (operator, binary) = expression.op_details()?;
        let ast::Expr::PrefixExpr(prefix) = expression.rhs()? else {
            return None;
        };
        let unary = prefix.op_kind()?;
        let sign = prefix.op_token()?.text_range();
        if operator.text_range().end() != sign.start() {
            return None;
        }
        let lhs_end = expression.lhs()?.syntax().text_range().end();
        let operand_start = prefix.expr()?.syntax().text_range().start();
        Some(Self {
            binary,
            unary,
            range: TextRange::new(lhs_end, operand_start),
            space_after_unary: sign.end() < operand_start,
        })
    }
}
