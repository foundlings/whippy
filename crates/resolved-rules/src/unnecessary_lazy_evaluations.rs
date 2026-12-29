use crate::option_transform::{Container, Proof, Site, constructor, empty_blocks, one};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList, ast::HasName};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_lazy_evaluations",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    let method = name.text();
    let (container, lazy) = match method {
        "unwrap_or_else" => {
            // A preceding map owns this fallback in the method dispatch.
            if let ast::Expr::MethodCallExpr(previous) =
                crate::extraction::ungroup(call.receiver()?)?
                && previous.name_ref()?.text() == "map"
            {
                return None;
            }
            (Container::OptionOrResult, "unwrap_or_else")
        },
        "ok_or_else" => (Container::Option, "ok_or_else"),
        "and_then" => (Container::OptionOrResult, "and_then"),
        "get_or_insert_with" => (Container::Option, "get_or_insert_with"),
        "or_else" => (Container::OptionOrResult, "or_else"),
        _ => return None,
    };
    let args = call.arg_list()?;
    let mut args = args.args();
    let body = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::ClosureExpr(closure) = crate::extraction::ungroup(body)? else {
        return None;
    };
    let parameters = closure.param_list()?.params().collect::<Vec<_>>();
    if parameters.len() > 1 {
        return None;
    }
    let expression = empty_blocks(closure.body()?)?;
    if !matches!(expression, ast::Expr::Literal(_))
        && !parameters
            .iter()
            .all(|parameter| parameter_is_unused(parameter, &expression))
    {
        return None;
    }
    let mut required = vec![Proof::named_method(call, container, lazy)];
    if matches!(expression, ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_))
        && plain_place(&expression)
    {
        required.push(Proof::no_drop(&expression));
    } else if !matches!(expression, ast::Expr::Literal(_)) {
        let ast::Expr::CallExpr(call_expr) = expression.clone() else {
            return None;
        };
        let argument = one(&call_expr)?;
        if !simple_value(&argument) {
            return None;
        }
        let variant = constructor(expression.clone())?;
        let name = variant.path()?.segment()?.name_ref()?;
        let item = match (method, name.text()) {
            ("and_then", "Err") => StandardItem::ResultErr,
            ("or_else", "Ok") => StandardItem::ResultOk,
            ("or_else", "Some") => StandardItem::OptionSome,
            _ => return None,
        };
        if !matches!(argument, ast::Expr::Literal(_)) {
            required.push(Proof::no_drop(&argument));
        }
        required.push(Proof::item(&variant, item));
        required.push(Proof::no_drop(&expression));
    }
    Some(Site::new(
        call.syntax(),
        &LINT,
        "unnecessary lazy evaluation",
        required,
    ))
}

fn simple_value(expression: &ast::Expr) -> bool {
    matches!(expression, ast::Expr::Literal(_))
        || matches!(expression, ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_))
            && plain_place(expression)
}

fn plain_place(expression: &ast::Expr) -> bool {
    let Some(expression) = crate::extraction::ungroup(expression.clone()) else {
        return false;
    };
    match expression {
        ast::Expr::PathExpr(_) => true,
        ast::Expr::FieldExpr(field) => field.expr().is_some_and(|receiver| plain_place(&receiver)),
        _ => false,
    }
}

fn parameter_is_unused(parameter: &ast::Param, expression: &ast::Expr) -> bool {
    let Some(pattern) = parameter.pat() else {
        return false;
    };
    match pattern {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(binding)
            if binding.ref_token().is_none() && binding.pat().is_none() =>
        {
            let Some(name) = binding.name() else {
                return false;
            };
            let matches_name = |path: &ast::PathExpr| {
                path.path()
                    .and_then(|path| path.as_single_name_ref())
                    .is_some_and(|used| used.text() == name.text())
            };
            let directly_used = match expression {
                ast::Expr::PathExpr(path) => matches_name(path),
                _ => false,
            };
            !directly_used
                && !expression
                    .syntax()
                    .descendants()
                    .filter_map(ast::PathExpr::cast)
                    .any(|path| matches_name(&path))
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_lazy_evaluations.rs"]
mod tests;
