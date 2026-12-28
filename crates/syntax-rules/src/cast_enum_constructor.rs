use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cast_enum_constructor",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    if !matches!(
        cast.ty()?.syntax().text().to_string().as_str(),
        "i8" | "u8"
            | "i16"
            | "u16"
            | "i32"
            | "u32"
            | "i64"
            | "u64"
            | "i128"
            | "u128"
            | "isize"
            | "usize"
    ) {
        return None;
    }
    let ast::Expr::PathExpr(path) = cast.expr()? else {
        return None;
    };
    let full_path = path.path()?.syntax().text().to_string();
    let mut segments = full_path.rsplit("::");
    let variant_name = segments.next()?;
    let enum_name = segments.next()?;
    let root = node.ancestors().last()?;
    let constructor = root.descendants().filter_map(ast::Enum::cast).any(|item| {
        item.name().is_some_and(|name| name.text() == enum_name)
            && item
                .variant_list()
                .into_iter()
                .flat_map(|list| list.variants())
                .any(|variant| {
                    variant
                        .name()
                        .is_some_and(|name| name.text() == variant_name)
                        && variant.syntax().text().to_string().contains('(')
                })
    });
    constructor.then_some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "cast of an enum tuple constructor to an integer",
    })
}

#[path = "tests/cast_enum_constructor.rs"]
#[cfg(test)]
mod tests;
