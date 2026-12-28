use ra_ap_syntax::{AstNode, SyntaxNode, ast::HasArgList, ast};
use whippy_candidate::Candidate;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::from_str_radix_10",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    if crate::constant_context::contains(node)
        || node
            .descendants()
            .any(|child| ast::MacroCall::can_cast(child.kind()))
    {
        return None;
    }
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let path = callee.path()?;
    let segment = path.segment()?;
    if segment.name_ref()?.text() != "from_str_radix" {
        return None;
    }
    let qualifier = path.qualifier()?;
    let primitive_segment = qualifier.segment()?;
    let primitive_name = primitive_segment.name_ref()?;
    let primitive = primitive_name.text();
    if !matches!(
        primitive,
        "i8" | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
    ) {
        return None;
    }
    let args = call.arg_list()?;
    let mut values = args.args();
    values.next()?;
    let radix = values.next()?;
    if values.next().is_some() {
        return None;
    }
    let ast::Expr::Literal(literal) = radix else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let Ok(value) = number.value() else {
        return None;
    };
    if value != 10 {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "this call to `from_str_radix` can be replaced with a call to `str::parse`",
    })
}

#[cfg(test)]
#[path = "tests/from_str_radix_10.rs"]
mod tests;
