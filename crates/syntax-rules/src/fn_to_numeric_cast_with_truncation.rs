use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fn_to_numeric_cast_with_truncation",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let target = cast.ty()?.syntax().text().to_string();
    if !matches!(target.as_str(), "i8" | "u8" | "i16" | "u16" | "i32" | "u32") {
        return None;
    }
    let ast::Expr::PathExpr(path) = cast.expr()? else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?.text().to_owned();
    if shadowed(node, &name) {
        return None;
    }
    let root = node.ancestors().last()?;
    let function = root
        .descendants()
        .filter_map(ast::Fn::cast)
        .any(|function| function.name().is_some_and(|item| item.text() == name));
    (function
        && !root.descendants().filter_map(ast::Enum::cast).any(|item| {
            item.variant_list()
                .into_iter()
                .flat_map(|list| list.variants())
                .any(|variant| variant.name().is_some_and(|item| item.text() == name))
        }))
    .then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "casting a function pointer to an integer truncates the value",
    })
}

fn shadowed(node: &SyntaxNode, name: &str) -> bool {
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let parameter_shadows = function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| parameter.pat())
        .filter_map(|pattern| match pattern {
            ast::Pat::IdentPat(binding) => binding.name(),
            _ => None,
        })
        .any(|binding| binding.text() == name);
    parameter_shadows
        || function.body().is_some_and(|body| {
            body.syntax()
                .descendants()
                .filter_map(ast::LetStmt::cast)
                .filter_map(|statement| statement.pat())
                .filter_map(|pattern| match pattern {
                    ast::Pat::IdentPat(binding) => binding.name(),
                    _ => None,
                })
                .any(|binding| binding.text() == name)
        })
}

#[path = "tests/fn_to_numeric_cast_with_truncation.rs"]
#[cfg(test)]
mod tests;
