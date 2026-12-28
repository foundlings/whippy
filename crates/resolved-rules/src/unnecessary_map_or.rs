use crate::option_transform::{Container, Proof, Site, closure, empty_blocks};
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasArgList, HasName},
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_map_or",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "map_or" {
        return None;
    }
    if matches!(
        crate::extraction::ungroup(call.receiver()?),
        Some(ast::Expr::MacroExpr(_))
    ) {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let fallback = args.next()?;
    let mapping = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::Literal(literal) = fallback else {
        return None;
    };
    let fallback_true = literal.syntax().text() == "true";
    let (parameter, body) = closure(mapping)?;
    let ast::Pat::IdentPat(parameter) = parameter else {
        return None;
    };
    let parameter_name = parameter.name()?.text().to_string();
    let body = empty_blocks(body)?;
    let ast::Expr::BinExpr(comparison) = body else {
        return None;
    };
    let ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated }) = comparison.op_kind()? else {
        return None;
    };
    if negated != fallback_true {
        return None;
    }
    let left = comparison.lhs()?;
    let right = comparison.rhs()?;
    let left_is_parameter = left.syntax().text().to_string() == parameter_name;
    let right_is_parameter = right.syntax().text().to_string() == parameter_name;
    let stable_other = if left_is_parameter {
        &right
    } else if right_is_parameter {
        &left
    } else {
        return None;
    };
    if !matches!(stable_other, ast::Expr::Literal(_)) {
        return None;
    }
    Some(Site::new(
        call.syntax(),
        &LINT,
        "this `map_or` call can be simplified",
        [Proof::named_method(
            call,
            Container::OptionOrResult,
            "map_or",
        )],
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_map_or.rs"]
mod tests;
