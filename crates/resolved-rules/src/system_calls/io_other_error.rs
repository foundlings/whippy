use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::ast::HasName as _;
use super::{Questions, Site, asked, inherent};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::io_other_error",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub fn lower(
    node: &ra_ap_syntax::SyntaxNode,
    supports: &impl Fn((u32, u32)) -> bool,
) -> Option<Site> {
    if !super::supported(supports, (1, 74)) {
        return None;
    }
    let call = ast::CallExpr::cast(node.clone())?;
    if !call
        .expr()?
        .syntax()
        .text()
        .to_string()
        .ends_with("Error::new")
    {
        return None;
    }
    let arguments: Vec<_> = call.arg_list()?.args().collect();
    if arguments.len() != 2 || !is_other(arguments.first()?, &call) {
        return None;
    }
    let range = call.syntax().text_range();
    Some(Site::new(
        &LINT,
        range,
        "this can be `std::io::Error::other(_)`",
        Questions {
            definition: Some(asked(range, Want::Definition)),
            receiver_type: None,
            result_type: None,
        },
        prove,
    ))
}

fn is_other(argument: &ast::Expr, call: &ast::CallExpr) -> bool {
    if argument
        .syntax()
        .text()
        .to_string()
        .contains("ErrorKind::Other")
    {
        return true;
    }
    let ast::Expr::PathExpr(path_expr) = argument else {
        return false;
    };
    let Some(name) = path_expr
        .path()
        .and_then(|path| path.segment()?.name_ref())
        .map(|name| name.text().to_string())
    else {
        return false;
    };
    let Some(block) = call.syntax().ancestors().find_map(ast::BlockExpr::cast) else {
        return false;
    };
    block.syntax().descendants()
        .filter_map(ast::LetStmt::cast)
        .any(|binding| {
            binding.syntax().text_range().start() < call.syntax().text_range().start()
                && binding.syntax().ancestors().find_map(ast::BlockExpr::cast).is_some_and(|owner| owner.syntax().text_range() == block.syntax().text_range())
                && matches!(binding.pat(), Some(ast::Pat::IdentPat(pattern)) if pattern.name().is_some_and(|found| found.text() == name.as_str()))
                && binding.initializer().is_some_and(|value| value.syntax().text().to_string().contains("ErrorKind::Other"))
        })
}

fn prove(facts: &Facts, asks: Questions) -> bool {
    asks.definition.is_some_and(|ask| {
        ["io::error::Error", "io::Error"]
            .into_iter()
            .any(|path| inherent(facts.definition(ask.span), path, "new"))
    })
}

#[cfg(test)]
#[path = "tests/io_other_error.rs"]
mod tests;
