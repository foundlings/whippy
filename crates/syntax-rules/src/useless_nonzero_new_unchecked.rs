use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::useless_nonzero_new_unchecked", groups: &["clippy::complexity", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    let function = call.expr()?.syntax().text().to_string().replace(' ', "");
    let arguments = call.arg_list()?.args().collect::<Vec<_>>();
    if !function.ends_with("NonZeroU32::new_unchecked") || arguments.len() != 1 { return None; }
    let item = node.ancestors().find_map(ast::Const::cast)?;
    let value = arguments.first()?.syntax().text().to_string();
    if value != "1" { return None; }
    let _ = item;
    Some(Candidate { lint: &LINT, range: node.text_range(), message: "use NonZeroU32::new and unwrap in this const context" })
}

#[cfg(test)]
#[path = "tests/useless_nonzero_new_unchecked.rs"]
mod tests;
