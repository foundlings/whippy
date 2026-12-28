use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::manual_is_infinite", groups: &["clippy::default", "clippy::style"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let outer = ast::BinExpr::cast(node.clone())?;
    if outer.op_kind()? != ast::BinaryOp::LogicOp(ast::LogicOp::Or) { return None; }
    let left = outer.lhs()?.syntax().text().to_string();
    let right = outer.rhs()?.syntax().text().to_string();
    if !left.contains("==") || !right.contains("==") { return None; }
    let function = node.ancestors().find_map(ast::Fn::cast)?.syntax().text().to_string();
    let matched = ["f32", "f64"].into_iter().any(|ty| {
        let positive = format!("{ty}::INFINITY");
        let negative = format!("{ty}::NEG_INFINITY");
        let left_name = left.split("==").next().map(str::trim);
        let right_name = right.split("==").next().map(str::trim);
        (left.contains(&positive) && right.contains(&negative) || left.contains(&negative) && right.contains(&positive))
            && left_name == right_name
            && left_name.is_some_and(|name| function.contains(&format!("{name}: {ty}")) || function.contains(&format!("let {name} = 1.0{ty}")))
    });
    matched.then_some(Candidate { lint: &LINT, range: node.text_range(), message: "manually checking if a float is infinite" })
}

#[cfg(test)]
#[path = "tests/manual_is_infinite.rs"]
mod tests;
