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
    let outer_name = call.name_ref()?;
    if !matches!(
        outer_name.text(),
        "unwrap_or" | "unwrap_or_else" | "unwrap_or_default"
    ) {
        return None;
    }
    let ast::Expr::MethodCallExpr(then) = call.receiver()? else {
        return None;
    };
    let then_item = match then.name_ref()?.text() {
        "then" if matches!(then.arg_list()?.args().next()?, ast::Expr::ClosureExpr(_)) => {
            StandardItem::BoolThen
        },
        "then_some" => StandardItem::BoolThenSome,
        _ => return None,
    };
    let receiver = crate::extraction::ungroup(then.receiver()?)?;
    let direct_boolean = match &receiver {
        ast::Expr::Literal(literal) => matches!(
            literal.syntax().text().to_string().as_str(),
            "true" | "false"
        ),
        ast::Expr::BinExpr(binary) => {
            matches!(binary.op_kind(), Some(ast::BinaryOp::CmpOp(_)))
        },
        ast::Expr::PathExpr(_) => true,
        ast::Expr::PrefixExpr(prefix) => matches!(prefix.op_kind(), Some(ast::UnaryOp::Deref)),
        _ => false,
    };
    if !direct_boolean {
        return None;
    }
    let unwrap_method = match outer_name.text() {
        "unwrap_or" => "unwrap_or",
        "unwrap_or_else" => {
            let fallback = call.arg_list()?.args().next()?;
            if !matches!(fallback, ast::Expr::ClosureExpr(_) | ast::Expr::PathExpr(_)) {
                return None;
            }
            "unwrap_or_else"
        },
        "unwrap_or_default" => "unwrap_or_default",
        _ => return None,
    };
    Some(Site::new(
        call.syntax(),
        &LINT,
        "this method chain can be written more clearly with `if .. else ..`",
        [
            Proof::standard(&then, then_item),
            Proof::boolean(&receiver),
            Proof::named_method(call, Container::Option, unwrap_method),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/obfuscated_if_else.rs"]
mod tests;
