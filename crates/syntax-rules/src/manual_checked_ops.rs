use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::manual_checked_ops", groups: &["clippy::complexity", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let branch = ast::IfExpr::cast(node.clone())?;
    let condition = branch.condition()?;
    let text = condition.syntax().text().to_string().replace(' ', "");
    let (divisor, zero_guard) = text.split_once("!=0").or_else(|| text.split_once("0!=")).or_else(|| text.split_once("==0"))?;
    let name = if divisor.is_empty() { return None; } else if divisor.ends_with("==") { divisor.trim_end_matches("==") } else { divisor };
    let body = branch.then_branch()?.syntax().text().to_string();
    let source = node.ancestors().find_map(ast::Fn::cast)?.syntax().text().to_string();
    let unsigned = ["u8", "u16", "u32", "u64", "u128", "usize"].iter().any(|ty| source.contains(&format!("{name}: {ty}")));
    let used = body.contains(&format!("/ {name}")) || body.contains(&format!("/{name}"));
    let _ = zero_guard;
    (unsigned && used).then_some(Candidate { lint: &LINT, range: condition.syntax().text_range(), message: "manual checked division" })
}

#[cfg(test)]
#[path = "tests/manual_checked_ops.rs"]
mod tests;
