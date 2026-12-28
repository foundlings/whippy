use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::manual_is_finite", groups: &["clippy::default", "clippy::style"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let outer = ast::BinExpr::cast(node.clone())?;
    if outer.op_kind()? != ast::BinaryOp::LogicOp(ast::LogicOp::And) { return None; }
    let left = outer.lhs()?;
    let right = outer.rhs()?;
    let (first, second) = (left.syntax().text().to_string(), right.syntax().text().to_string());
    if !first.contains("!=") || !second.contains("!=") { return None; }
    let function = node.ancestors().find_map(ast::Fn::cast)?.syntax().text().to_string();
    let pair = ["f32", "f64"].into_iter().find_map(|ty| {
        let infinity = format!("{ty}::INFINITY");
        let negative = format!("{ty}::NEG_INFINITY");
        if first.contains(&infinity) && second.contains(&negative) { Some((ty, first.split("!=").next()?.trim(), second.split("!=").next()?.trim())) }
        else if first.contains(&negative) && second.contains(&infinity) { Some((ty, first.split("!=").next()?.trim(), second.split("!=").next()?.trim())) }
        else { None }
    })?;
    let typed = function.contains(&format!("{}: {}", pair.1, pair.0))
        || function.contains(&format!("let {} = 1.0{}", pair.1, pair.0));
    (pair.1 == pair.2 && typed).then_some(Candidate {
        lint: &LINT, range: node.text_range(), message: "manually checking if a float is finite",
    })
}

#[cfg(test)]
#[path = "tests/manual_is_finite.rs"]
mod tests;
