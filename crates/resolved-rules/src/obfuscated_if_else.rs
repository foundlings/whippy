use crate::option_transform::{Container, Proof, Site};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::obfuscated_if_else",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if !matches!(
        call.name_ref()?.text(),
        "unwrap_or" | "unwrap_or_else" | "unwrap_or_default"
    ) {
        return None;
    }
    let ast::Expr::MethodCallExpr(then) = call.receiver()? else {
        return None;
    };
    if !matches!(then.name_ref()?.text(), "then" | "then_some") {
        return None;
    }
    let then_name = then.name_ref()?.text();
    let then_argument = then.arg_list()?.args().next()?;
    if then_name == "then" && !matches!(then_argument, ast::Expr::ClosureExpr(_)) {
        return None;
    }
    let receiver = crate::extraction::ungroup(then.receiver()?)?;
    let direct_boolean = match receiver {
        ast::Expr::Literal(literal) => matches!(
            literal.syntax().text().to_string().as_str(),
            "true" | "false"
        ),
        ast::Expr::BinExpr(binary) => {
            matches!(binary.op_kind(), Some(ast::BinaryOp::CmpOp(_)))
        }
        ast::Expr::PathExpr(_) => true,
        _ => false,
    };
    if !direct_boolean {
        return None;
    }
    let outer_name = call.name_ref()?.text();
    let unwrap_method = match outer_name {
        "unwrap_or" => "unwrap_or",
        "unwrap_or_else" => {
            let fallback = call.arg_list()?.args().next()?;
            if !matches!(fallback, ast::Expr::ClosureExpr(_) | ast::Expr::PathExpr(_)) {
                return None;
            }
            "unwrap_or_else"
        }
        "unwrap_or_default" => "unwrap_or_default",
        _ => return None,
    };
    let then_item = if then_name == "then" {
        StandardItem::BoolThen
    } else {
        StandardItem::BoolThenSome
    };
    Some(Site::new(
        call.syntax(),
        &LINT,
        "this method chain can be written more clearly with `if .. else ..`",
        [
            Proof::standard(then, then_item),
            Proof::named_method(call, Container::Option, unwrap_method),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/obfuscated_if_else.rs"]
mod tests;
