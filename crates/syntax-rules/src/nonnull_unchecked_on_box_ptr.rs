use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::nonnull_unchecked_on_box_ptr",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

/// Finds the direct standard `NonNull::new_unchecked(Box::into_raw(value))` form.
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let outer = ast::CallExpr::cast(node.clone())?;
    let name = path_name(outer.expr()?)?;
    if name != "new_unchecked" || !standard_non_null(node) {
        return None;
    }
    let arguments = outer.arg_list()?.args().collect::<Vec<_>>();
    let [argument] = arguments.as_slice() else {
        return None;
    };
    let inner = ast::CallExpr::cast(argument.syntax().clone())?;
    if path_name(inner.expr()?)? != "into_raw" || !standard_box(node) {
        return None;
    }
    let range = node
        .ancestors()
        .find_map(ast::BlockExpr::cast)
        .filter(|block| {
            block.unsafe_token().is_some()
                && block
                    .stmt_list()
                    .is_none_or(|statements| statements.statements().next().is_none())
                && block
                    .stmt_list()
                    .and_then(|statements| statements.tail_expr())
                    .is_some_and(|tail| tail.syntax().text_range() == node.text_range())
        })
        .and_then(|block| block.unsafe_token())
        .map_or_else(|| node.text_range(), |token| token.text_range());
    Some(Candidate {
        lint: &LINT,
        range,
        message: "use of `NonNull::new_unchecked` with `Box::into_raw`",
    })
}

fn path_name(expression: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expression else {
        return None;
    };
    Some(path.path()?.segment()?.name_ref()?.text().to_owned())
}

fn standard_non_null(node: &SyntaxNode) -> bool {
    let text = node
        .ancestors()
        .last()
        .map_or_else(|| node.text().to_string(), |root| root.text().to_string());
    text.contains("use std::ptr::NonNull")
        || text.contains("use core::ptr::NonNull")
        || node.text().to_string().contains("std::ptr::NonNull::")
        || node.text().to_string().contains("core::ptr::NonNull::")
}

fn standard_box(node: &SyntaxNode) -> bool {
    let Some(root) = node.ancestors().last() else {
        return false;
    };
    let local_definition = root.descendants().any(|child| {
        let is_struct = ast::Struct::cast(child.clone())
            .and_then(|item| item.name())
            .is_some_and(|name| name.text() == "Box");
        let is_enum = ast::Enum::cast(child.clone())
            .and_then(|item| item.name())
            .is_some_and(|name| name.text() == "Box");
        let is_alias = ast::TypeAlias::cast(child)
            .and_then(|item| item.name())
            .is_some_and(|name| name.text() == "Box");
        is_struct || is_enum || is_alias
    });
    let text = root.text().to_string();
    let custom_import = text.lines().any(|line| {
        let line = line.trim();
        line.starts_with("use ")
            && line.contains("::Box")
            && !line.starts_with("use std::boxed::Box")
            && !line.starts_with("use alloc::boxed::Box")
    });
    !local_definition && !custom_import
}

#[path = "tests/nonnull_unchecked_on_box_ptr.rs"]
#[cfg(test)]
mod tests;
