use crate::option_transform::{Container, Proof, Site, closure};
use ra_ap_syntax::{AstNode, ast, ast::HasAttrs};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_option_map_or_else",
    groups: &["clippy::all", "clippy::suspicious", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "map_or_else" {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let _fallback = args.next()?;
    let mapping = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let identity = match mapping {
        ast::Expr::PathExpr(path) => Proof::item(&path, StandardItem::Identity),
        mapping => {
            let (parameter, body) = closure(mapping)?;
            let output = forwarding_output(parameter, body)?;
            Proof::unchanged(&output)
        },
    };
    Some(Site::new(
        call.syntax(),
        &LINT,
        "unused map closure when calling Option::map_or_else",
        [
            Proof::named_method(call, Container::Option, "map_or_else"),
            identity,
        ],
    ))
}

#[derive(Clone)]
enum ForwardedValue {
    Local(String),
    Tuple(Vec<String>),
}

fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(parenthesized) = expression {
        expression = parenthesized.expr()?;
    }
    Some(expression)
}

fn local_binding_name(pattern: ast::Pat) -> Option<String> {
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    if binding.ref_token().is_some() || binding.mut_token().is_some() || binding.pat().is_some() {
        return None;
    }
    Some(binding.name()?.text().to_owned())
}

fn tuple_binding_names(pattern: ast::Pat) -> Option<Vec<String>> {
    let ast::Pat::TuplePat(tuple) = pattern else {
        return None;
    };
    let names = tuple
        .fields()
        .map(local_binding_name)
        .collect::<Option<Vec<_>>>()?;
    (names.len() >= 2).then_some(names)
}

fn local_path_name(expression: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = ungroup(expression)? else {
        return None;
    };
    Some(path.path()?.as_single_name_ref()?.text().to_owned())
}

fn tuple_output_names(expression: ast::Expr) -> Option<Vec<String>> {
    let ast::Expr::TupleExpr(tuple) = ungroup(expression)? else {
        return None;
    };
    let names = tuple
        .fields()
        .map(local_path_name)
        .collect::<Option<Vec<_>>>()?;
    (names.len() >= 2).then_some(names)
}

fn forwarding_output(parameter: ast::Pat, body: ast::Expr) -> Option<ast::Expr> {
    let initial = if let Some(name) = local_binding_name(parameter.clone()) {
        ForwardedValue::Local(name)
    } else {
        ForwardedValue::Tuple(tuple_binding_names(parameter)?)
    };
    let (statements, output) = forwarding_parts(body)?;
    let mut current = initial;
    for statement in statements {
        let ast::Stmt::LetStmt(binding) = statement else {
            return None;
        };
        if binding.ty().is_some()
            || binding.let_else().is_some()
            || binding.attrs().next().is_some()
        {
            return None;
        }
        let source = local_path_name(binding.initializer()?)?;
        let ForwardedValue::Local(previous) = current else {
            return None;
        };
        if source != previous {
            return None;
        }
        current = if let Some(name) = local_binding_name(binding.pat()?) {
            ForwardedValue::Local(name)
        } else {
            ForwardedValue::Tuple(tuple_binding_names(binding.pat()?)?)
        };
    }
    match current {
        ForwardedValue::Local(name) => {
            (local_path_name(output.clone()).as_deref() == Some(name.as_str())).then_some(output)
        },
        ForwardedValue::Tuple(names) => {
            (tuple_output_names(output.clone()).as_ref() == Some(&names)).then_some(output)
        },
    }
}

fn forwarding_parts(body: ast::Expr) -> Option<(Vec<ast::Stmt>, ast::Expr)> {
    match ungroup(body)? {
        ast::Expr::BlockExpr(block)
            if block.modifier().is_none() && block.label().is_none() =>
        {
            let statements = block.stmt_list()?;
            let mut preceding = statements.statements().collect::<Vec<_>>();
            if let Some(tail) = statements.tail_expr() {
                return Some((preceding, tail));
            }
            let ast::Stmt::ExprStmt(statement) = preceding.pop()? else {
                return None;
            };
            let ast::Expr::ReturnExpr(returned) = statement.expr()? else {
                return None;
            };
            Some((preceding, returned.expr()?))
        },
        ast::Expr::ReturnExpr(returned) => Some((Vec::new(), returned.expr()?)),
        expression => Some((Vec::new(), expression)),
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_option_map_or_else.rs"]
mod tests;
