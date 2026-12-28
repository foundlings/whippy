use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_dangling_ptr",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

/// Checks aligned literal one and matching standard `align_of` casts to written raw pointers.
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
    let pointee = pointer.ty()?.syntax().text().to_string().replace(' ', "");
    let aligned_call = ast::CallExpr::cast(expression.syntax().clone()).is_some_and(|call| {
        let Some(ast::Expr::PathExpr(path)) = call.expr() else {
            return false;
        };
        let path_text = path.syntax().text().to_string().replace(' ', "");
        let root = node
            .ancestors()
            .last()
            .map(|root| root.text().to_string())
            .unwrap_or_default();
        let standard = path_text.starts_with("std::mem::align_of::<")
            || path_text.starts_with("core::mem::align_of::<")
            || (path_text.starts_with("mem::align_of::<")
                && (root.contains("use std::mem")
                    || root.contains("use core::mem")
                    || root.contains("use std::mem::align_of")
                    || root.contains("use core::mem::align_of")));
        standard && path_text.contains(&format!("::<{pointee}>"))
    });
    let literal_one = if let ast::Expr::Literal(literal) = expression {
        if let ast::LiteralKind::IntNumber(number) = literal.kind() {
            let (_, digits, suffix) = number.split_into_parts();
            digits == "1"
                && matches!(
                    suffix,
                    "" | "i32" | "u32" | "i64" | "u64" | "usize" | "isize"
                )
        } else {
            false
        }
    } else {
        false
    };
    if !literal_one && !aligned_call {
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
