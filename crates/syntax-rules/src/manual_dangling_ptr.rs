use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_dangling_ptr",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

/// Checks positive literal one cast to a written raw pointer.
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let cast = ast::CastExpr::cast(node.clone())?;
    let ast::Type::PtrType(pointer) = cast.ty()? else {
        return None;
    };
    if !matches!(
        pointer.ty()?.syntax().text().to_string().as_str(),
        "u8" | "i8"
            | "u16"
            | "i16"
            | "u32"
            | "i32"
            | "u64"
            | "i64"
            | "u128"
            | "i128"
            | "usize"
            | "isize"
            | "bool"
            | "char"
    ) {
        return None;
    }
    let expression = cast.expr()?;
    let ast::Expr::Literal(literal) = expression else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let (_, digits, suffix) = number.split_into_parts();
    if digits != "1"
        || !matches!(
            suffix,
            "" | "i32" | "u32" | "i64" | "u64" | "usize" | "isize"
        )
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: node.text_range(),
        message: "manual creation of a dangling pointer",
    })
}

#[path = "tests/manual_dangling_ptr.rs"]
#[cfg(test)]
mod tests;
