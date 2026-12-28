use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::manual_isolate_lowest_one", groups: &["clippy::complexity", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let expression = ast::BinExpr::cast(node.clone())?;
    if expression.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::BitAnd) { return None; }
    let left = expression.lhs()?;
    let right = expression.rhs()?;
    let left_text = left.syntax().text().to_string();
    let right_text = right.syntax().text().to_string();
    let (base, negated) = if right_text == format!("{left_text}.wrapping_neg()") { (left_text, right_text) }
        else if left_text == format!("{right_text}.wrapping_neg()") { (right_text, left_text) }
        else { return None; };
    let _ = negated;
    let source = node.ancestors().find_map(ast::Fn::cast)?.syntax().text().to_string();
    let name = base.trim();
    let has_integer_parameter = source.contains(&format!("{name}: u")) || source.contains(&format!("{name}: i"));
    has_integer_parameter.then_some(Candidate { lint: &LINT, range: node.text_range(), message: "manual implementation of `isolate_lowest_one`" })
}

#[cfg(test)]
#[path = "tests/manual_isolate_lowest_one.rs"]
mod tests;
