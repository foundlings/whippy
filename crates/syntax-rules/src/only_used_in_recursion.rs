//! Detect a parameter passed unchanged only to direct recursive calls.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint { name: "clippy::only_used_in_recursion", groups: &["clippy::complexity", "clippy::default"], default: Level::Warn };

pub fn check(node: &SyntaxNode) -> Vec<Candidate> {
    let Some(function) = ast::Fn::cast(node.clone()) else { return Vec::new(); };
    let Some(name) = function.name() else { return Vec::new(); };
    let Some(parameters) = function.param_list() else { return Vec::new(); };
    let Some(body) = function.body() else { return Vec::new(); };
    let calls: Vec<_> = body.syntax().descendants().filter_map(ast::CallExpr::cast)
        .filter(|call| call.expr().is_some_and(|callee| callee.syntax().text().to_string() == name.text()))
        .collect();
    if calls.is_empty() { return Vec::new(); }
    parameters.params().filter_map(|parameter| {
        let pattern = parameter.pat()?;
        let ident = ast::IdentPat::cast(pattern.syntax().clone())?;
        let spelling = ident.name()?.text().to_owned();
        if spelling.starts_with('_') { return None; }
        let mut recursive_argument = false;
        for call in &calls {
            let arguments = call.arg_list()?;
            for argument in arguments.args() {
                if argument.syntax().text().to_string() == spelling { recursive_argument = true; }
            }
        }
        let occurrences: Vec<_> = body.syntax().descendants().filter_map(ast::NameRef::cast)
            .filter(|reference| reference.text() == spelling).collect();
        (recursive_argument && occurrences.len() == 1).then_some(Candidate {
            lint: &LINT, range: ident.name()?.syntax().text_range(), message: "parameter is only used in recursion",
        })
    }).collect()
}

#[cfg(test)]
#[path = "tests/only_used_in_recursion.rs"]
mod tests;
