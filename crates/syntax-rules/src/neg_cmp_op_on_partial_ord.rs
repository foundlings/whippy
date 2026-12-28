use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::neg_cmp_op_on_partial_ord", groups: &["clippy::complexity", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let prefix = ast::PrefixExpr::cast(node.clone())?;
    if prefix.op_kind()? != ast::UnaryOp::Not { return None; }
    let mut inner = prefix.expr()?;
    while let ast::Expr::ParenExpr(paren) = inner {
        inner = paren.expr()?;
    }
    let comparison = ast::BinExpr::cast(inner.syntax().clone())?;
    if !matches!(comparison.op_kind()?, ast::BinaryOp::CmpOp(ast::CmpOp::Ord { .. })) { return None; }
    let left = comparison.lhs()?.syntax().text().to_string();
    let source = node.ancestors().find_map(ast::Fn::cast)?.syntax().text().to_string();
    let partial_float = ["f32", "f64"].iter().any(|ty| source.contains(&format!("{}: {ty}", left.trim())));
    partial_float.then_some(Candidate { lint: &LINT, range: node.text_range(), message: "negated comparison on a partially ordered float" })
}

#[cfg(test)]
#[path = "tests/neg_cmp_op_on_partial_ord.rs"]
mod tests;
