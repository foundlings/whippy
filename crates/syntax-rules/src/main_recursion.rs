//! Detect a direct call from the executable entry point to itself.
use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::main_recursion",
    groups: &["clippy::style", "clippy::default"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let function = ast::Fn::cast(node.clone())?;
    if function.name()?.text() != "main"
        || node
            .ancestors()
            .any(|ancestor| ast::Module::can_cast(ancestor.kind()))
        || node
            .ancestors()
            .last()
            .is_some_and(|root| root.text().to_string().contains("no_std"))
    {
        return None;
    }
    let body = function.body()?;
    body.syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .find_map(|call| {
            let callee = call.expr()?;
            (callee.syntax().text().to_string() == "main"
                && call
                    .arg_list()
                    .is_some_and(|arguments| arguments.args().next().is_none()))
            .then_some(Candidate {
                lint: &LINT,
                range: callee.syntax().text_range(),
                message: "recursing into entrypoint `main`",
            })
        })
}

#[cfg(test)]
#[path = "tests/main_recursion.rs"]
mod tests;
