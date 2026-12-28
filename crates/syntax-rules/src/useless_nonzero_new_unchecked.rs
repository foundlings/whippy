use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::useless_nonzero_new_unchecked", groups: &["clippy::complexity", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    let function = call.expr()?.syntax().text().to_string().replace(' ', "");
    let arguments = call.arg_list()?.args().collect::<Vec<_>>();
    if !function.contains("NonZero") || !function.ends_with("::new_unchecked") || arguments.len() != 1 { return None; }
    let file = node.ancestors().find_map(ast::SourceFile::cast)?.syntax().text().to_string();
    let const_function = node.ancestors().find_map(ast::Fn::cast).is_some_and(|function| function.syntax().text().to_string().contains("const fn"));
    let const_context = node.ancestors().any(|ancestor| ast::Const::can_cast(ancestor.kind()))
        || const_function || node.ancestors().any(|ancestor| ancestor.text().to_string().trim_start().starts_with("const {"));
    if !const_context || !file.contains("std::num::") && !file.contains("use std::num") && !file.contains("core::num::") && !file.contains("use core::num") { return None; }
    let value = arguments.first()?.syntax().text().to_string();
    if value.parse::<u128>().is_err() || value == "0" { return None; }
    Some(Candidate { lint: &LINT, range: node.text_range(), message: "use NonZero::new and unwrap in this const context" })
}

#[cfg(test)]
#[path = "tests/useless_nonzero_new_unchecked.rs"]
mod tests;
