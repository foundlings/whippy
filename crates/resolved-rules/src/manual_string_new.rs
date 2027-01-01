use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::StringFact;
use whippy_levels::{Level, Lint};
use crate::string_sites::{Site, fact, one_argument, peel, range};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_string_new",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

fn empty_string(expr: ast::Expr) -> bool {
    matches!(peel(expr), Some(ast::Expr::Literal(literal))
        if matches!(literal.kind(), ast::LiteralKind::String(value) if value.value().is_ok_and(|value| value.is_empty())))
}

fn called_name(call: &ast::CallExpr) -> Option<String> {
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    Some(path.path()?.syntax().text().to_string())
}

fn constructor(expr: &ast::Expr) -> bool {
    let ast::Expr::CallExpr(call) = expr else {
        return false;
    };
    let Some(name) = called_name(call) else {
        return false;
    };
    let Some(argument) = one_argument(call) else {
        return false;
    };
    let plain = matches!(
        name.as_str(),
        "String::from" | "<String>::from" | "From::from"
    );
    let try_from = matches!(
        name.as_str(),
        "String::try_from" | "<String>::try_from" | "TryFrom::try_from"
    );
    (plain || try_from) && empty_string(argument)
}

fn candidate(expr: &ast::Expr) -> bool {
    match expr {
        ast::Expr::MethodCallExpr(call) => {
            let Some(name) = call.name_ref() else {
                return false;
            };
            match name.text() {
                "to_owned" | "to_string" | "into"
                    if call
                        .arg_list()
                        .is_some_and(|args| args.args().next().is_none()) =>
                {
                    call.receiver().is_some_and(empty_string)
                },
                "unwrap"
                    if call
                        .arg_list()
                        .is_some_and(|args| args.args().next().is_none()) =>
                {
                    call.receiver()
                        .is_some_and(|receiver| constructor(&receiver))
                },
                "expect" if call.arg_list().is_some_and(|args| args.args().count() == 1) => call
                    .receiver()
                    .is_some_and(|receiver| constructor(&receiver)),
                _ => false,
            }
        },
        ast::Expr::CallExpr(_) => constructor(expr),
        _ => false,
    }
}

pub(crate) fn lower(node: &SyntaxNode) -> Option<Site> {
    let expr = ast::Expr::cast(node.clone())?;
    if !candidate(&expr) {
        return None;
    }
    let span = range(&expr);
    Some(
        Site::new(
            &LINT,
            span,
            "empty String is being created manually",
            [fact(&expr, StringFact::OwnedString)],
        )
        .with_machine_edit(span, "String::new()"),
    )
}
