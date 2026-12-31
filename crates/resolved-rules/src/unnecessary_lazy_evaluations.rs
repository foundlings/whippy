use crate::option_transform::{Container, Proof, Site, constructor, empty_blocks, one};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList, ast::HasName};
use whippy_evidence::{StandardItem, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_lazy_evaluations",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    let method = name.text();
    if method == "then" {
        return lower_bool_then(call);
    }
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
    if method == "unwrap_or_else" && written_deref(&expression) {
        required = vec![
            Proof::named_method(call, Container::Option, lazy),
            Proof::Holds(crate::ask(
                expression.syntax().text_range(),
                Want::EagerDeref,
            )),
        ];
    } else if method == "get_or_insert_with"
        && closure.ret_type().is_some()
        && empty_shared_array(expression.clone())
    {
        required.push(Proof::option_type(&call.receiver()?));
    } else if method == "unwrap_or_else"
        && let Some(variant) = literal_tuple_constructor(&expression)
    {
        required = vec![
            Proof::named_method(call, Container::Option, lazy),
            Proof::item(&variant, StandardItem::OptionSome),
        ];
    } else if matches!(expression, ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_))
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

fn literal_tuple_constructor(expression: &ast::Expr) -> Option<ast::PathExpr> {
    let ast::Expr::CallExpr(call) = expression else {
        return None;
    };
    let ast::Expr::TupleExpr(tuple) = one(call)? else {
        return None;
    };
    if !tuple
        .fields()
        .all(|field| matches!(field, ast::Expr::Literal(_)))
    {
        return None;
    }
    let variant = constructor(expression.clone())?;
    (variant.path()?.segment()?.name_ref()?.text() == "Some").then_some(variant)
}

fn written_deref(expression: &ast::Expr) -> bool {
    if let ast::Expr::PrefixExpr(prefix) = expression {
        return prefix.op_kind() == Some(ast::UnaryOp::Deref);
    }
    matches!(expression, ast::Expr::RefExpr(reference)
        if reference.mut_token().is_none() && reference.raw_token().is_none()
            && matches!(reference.expr(), Some(ast::Expr::PathExpr(_))))
}

fn lower_bool_then(call: &ast::MethodCallExpr) -> Option<Site> {
    let ast::Expr::ClosureExpr(closure) = crate::extraction::ungroup(one(call)?)? else {
        return None;
    };
    if closure.async_token().is_some()
        || closure.gen_token().is_some()
        || closure.param_list()?.params().next().is_some()
    {
        return None;
    }
    let body = crate::extraction::ungroup(closure.body()?)?;
    let mut required = vec![Proof::item(call, StandardItem::BoolThen)];
    if !matches!(&body, ast::Expr::BlockExpr(block) if block.modifier().is_none()
        && block.label().is_none() && block.stmt_list().is_some_and(|list|
            list.statements().next().is_none() && list.tail_expr().is_none()))
    {
        let value = empty_blocks(body)?;
        if matches!(value, ast::Expr::PathExpr(_)) {
            required.push(Proof::numeric_value(&value));
        } else if matches!(value, ast::Expr::BinExpr(_) | ast::Expr::PrefixExpr(_)) {
            arithmetic(value, &mut required, 0)?;
        } else if !matches!(value, ast::Expr::Literal(_)) && !empty_shared_array(value) {
            return None;
        }
    }
    Some(Site::new(
        call.syntax(),
        &LINT,
        "unnecessary closure used with `bool::then`",
        required,
    ))
}

#[derive(PartialEq, Eq)]
enum Operand {
    Constant,
    Runtime,
}

// Follow Clippy's eager_or_lazy distinction between constant arithmetic
// (even compiler-diagnosed overflow) and possible runtime panics.
fn arithmetic(expr: ast::Expr, proofs: &mut Vec<Proof>, depth: usize) -> Option<Operand> {
    use ast::{ArithOp, BinaryOp, Expr, LiteralKind, UnaryOp};
    if depth > 24 {
        return None;
    }
    let expr = crate::extraction::ungroup(expr)?;
    let range = expr.syntax().text_range();
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unsupported expression forms do not prove eager evaluation safe"
    )]
    match expr {
        Expr::Literal(literal)
            if matches!(
                literal.kind(),
                LiteralKind::IntNumber(_) | LiteralKind::FloatNumber(_)
            ) =>
        {
            Some(Operand::Constant)
        },
        Expr::PathExpr(path) if path.path()?.as_single_name_ref().is_some() => {
            proofs.push(Proof::numeric_value(&path));
            Some(Operand::Runtime)
        },
        Expr::PathExpr(_) => {
            proofs.push(Proof::Holds(crate::ask(range, Want::PrimitiveIntegerBound)));
            Some(Operand::Constant)
        },
        Expr::PrefixExpr(prefix) if prefix.op_kind()? == UnaryOp::Neg => {
            let inner = arithmetic(prefix.expr()?, proofs, depth.checked_add(1)?)?;
            (inner == Operand::Constant).then_some(inner)
        },
        Expr::BinExpr(binary) => {
            let BinaryOp::ArithOp(op) = binary.op_kind()? else {
                return None;
            };
            let lhs = arithmetic(binary.lhs()?, proofs, depth.checked_add(1)?)?;
            let rhs = crate::extraction::ungroup(binary.rhs()?)?;
            let right = arithmetic(rhs.clone(), proofs, depth.checked_add(1)?)?;
            match op {
                ArithOp::Add | ArithOp::Sub | ArithOp::Mul => {
                    if lhs == Operand::Runtime || right == Operand::Runtime {
                        proofs.push(Proof::FloatValue(crate::ask(range, Want::Type)));
                        return Some(Operand::Runtime);
                    }
                },
                ArithOp::Shl | ArithOp::Shr | ArithOp::Div | ArithOp::Rem => {
                    if right != Operand::Constant {
                        return None;
                    }
                    if lhs == Operand::Runtime && matches!(op, ArithOp::Div | ArithOp::Rem) {
                        // An unknown signed minimum divided by -1 can overflow.
                        crate::operator_value::literal_integer(rhs)?;
                    }
                    return Some(lhs);
                },
                ArithOp::BitXor | ArithOp::BitOr | ArithOp::BitAnd => return None,
            }
            Some(Operand::Constant)
        },
        _ => None,
    }
}

fn empty_shared_array(value: ast::Expr) -> bool {
    let ast::Expr::RefExpr(reference) = value else {
        return false;
    };
    let Some(ast::Expr::ArrayExpr(array)) = reference.expr() else {
        return false;
    };
    let ast::ArrayExprKind::ElementList(mut elements) = array.kind() else {
        return false;
    };
    reference.mut_token().is_none() && reference.raw_token().is_none() && elements.next().is_none()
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
    matches!(expression, ast::Expr::PathExpr(_))
        || matches!(expression, ast::Expr::FieldExpr(field)
            if field.expr().is_some_and(|receiver| plain_place(&receiver)))
}

fn parameter_is_unused(parameter: &ast::Param, expression: &ast::Expr) -> bool {
    let Some(pattern) = parameter.pat() else {
        return false;
    };
    if matches!(pattern, ast::Pat::WildcardPat(_)) {
        return true;
    }
    let ast::Pat::IdentPat(binding) = pattern else {
        return false;
    };
    if binding.ref_token().is_some() || binding.pat().is_some() {
        return false;
    }
    let Some(name) = binding.name() else {
        return false;
    };
    let matches_name = |path: &ast::PathExpr| {
        path.path()
            .and_then(|path| path.as_single_name_ref())
            .is_some_and(|used| used.text() == name.text())
    };
    !matches!(expression, ast::Expr::PathExpr(path) if matches_name(path))
        && !expression
            .syntax()
            .descendants()
            .filter_map(ast::PathExpr::cast)
            .any(|path| matches_name(&path))
}

#[cfg(test)]
#[path = "tests/unnecessary_lazy_evaluations.rs"]
mod tests;
