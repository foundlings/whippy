//! Shared syntax helpers for direct `Option` and `Result` control flow.
use crate::pattern_sites::{ask, unparenthesized, variant_pattern_name};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_evidence::{Ask, StandardItem, StandardVariant, Want};

pub(crate) fn variant(pattern: &ast::Pat, variant: StandardVariant) -> Ask {
    ask(pattern, Want::StandardVariant(variant))
}

pub(crate) fn item(node: &impl AstNode, item: StandardItem) -> Ask {
    ask(node, Want::StandardItem(item))
}

pub(crate) fn is_variant_name(pattern: &ast::Pat, expected: &str) -> bool {
    variant_pattern_name(pattern).as_deref() == Some(expected)
        && variant_parent(pattern).is_none_or(|parent| {
            matches!(
                (expected, parent.as_str()),
                ("Some" | "None", "Option") | ("Ok" | "Err", "Result")
            )
        })
}

fn variant_parent(pattern: &ast::Pat) -> Option<String> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only path and tuple constructor patterns identify the variant"
    )]
    let path = match pattern {
        ast::Pat::TupleStructPat(tuple) => tuple.path()?,
        ast::Pat::PathPat(path) => path.path()?,
        _ => return None,
    };
    Some(path.qualifier()?.segment()?.name_ref()?.text().to_string())
}

pub(crate) fn unwrapped_binding(pattern: &ast::Pat, expected: &str) -> Option<(String, Ask)> {
    let pattern = unparenthesized(pattern.clone())?;
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return None;
    };
    if !is_variant_name(&ast::Pat::TupleStructPat(tuple.clone()), expected) {
        return None;
    }
    let mut fields = tuple.fields();
    let field = unparenthesized(fields.next()?)?;
    if fields.next().is_some() {
        return None;
    }
    let ast::Pat::IdentPat(binding) = field else {
        return None;
    };
    if binding.pat().is_some() || binding.ref_token().is_some() {
        return None;
    }
    Some((
        binding.name()?.text().to_string(),
        variant(
            &ast::Pat::TupleStructPat(tuple),
            match expected {
                "Some" => StandardVariant::OptionSome,
                "Ok" => StandardVariant::ResultOk,
                "Err" => StandardVariant::ResultErr,
                _ => return None,
            },
        ),
    ))
}

pub(crate) fn single_variant(
    pattern: &ast::Pat,
    expected: &str,
    variant: StandardVariant,
) -> Option<Ask> {
    let pattern = unparenthesized(pattern.clone())?;
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return None;
    };
    if !is_variant_name(&ast::Pat::TupleStructPat(tuple.clone()), expected)
        || tuple.fields().count() != 1
    {
        return None;
    }
    Some(crate::pattern_sites::ask(
        &ast::Pat::TupleStructPat(tuple),
        Want::StandardVariant(variant),
    ))
}

pub(crate) fn constructor_argument(expr: &ast::Expr, name: &str) -> Option<ast::Expr> {
    let ast::Expr::CallExpr(call) = expr else {
        return None;
    };
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let path = callee.path()?;
    if path.segment()?.name_ref()?.text() != name || !standard_variant_path(&path, name) {
        return None;
    }
    let mut args = call.arg_list()?.args();
    let inner = args.next()?;
    (args.next().is_none() && constructor_ask(expr, name).is_some()).then_some(inner)
}

pub(crate) fn constructor_ask(expr: &ast::Expr, name: &str) -> Option<Ask> {
    let ast::Expr::CallExpr(call) = expr else {
        return None;
    };
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let path = callee.path()?;
    if path.segment()?.name_ref()?.text() != name || !standard_variant_path(&path, name) {
        return None;
    }
    let expected = match name {
        "Some" => StandardItem::OptionSome,
        "None" => StandardItem::OptionNone,
        "Ok" => StandardItem::ResultOk,
        "Err" => StandardItem::ResultErr,
        _ => return None,
    };
    Some(item(&callee, expected))
}

pub(crate) fn constructor_path_ask(expr: &ast::Expr, name: &str) -> Option<Ask> {
    let ast::Expr::PathExpr(path_expr) = expr else {
        return None;
    };
    let path = path_expr.path()?;
    if path.segment()?.name_ref()?.text() != name || !standard_variant_path(&path, name) {
        return None;
    }
    let expected = match name {
        "Some" => StandardItem::OptionSome,
        "None" => StandardItem::OptionNone,
        "Ok" => StandardItem::ResultOk,
        "Err" => StandardItem::ResultErr,
        _ => return None,
    };
    Some(item(path_expr, expected))
}

pub(crate) fn plain_expr(expr: ast::Expr) -> Option<ast::Expr> {
    let mut expr = crate::tail_position::unparenthesized(expr)?;
    while let ast::Expr::BlockExpr(block) = expr {
        let list = block.stmt_list()?;
        if list.statements().next().is_some() {
            return None;
        }
        expr = crate::tail_position::unparenthesized(list.tail_expr()?)?;
    }
    Some(expr)
}

pub(crate) fn integer_zero(expression: &ast::Expr) -> bool {
    let ast::Expr::Literal(literal) = expression else {
        return false;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return false;
    };
    number
        .split_into_parts()
        .1
        .chars()
        .all(|digit| digit == '0' || digit == '_')
}

pub(crate) fn simple_default_literal(expression: &ast::Expr) -> bool {
    if integer_zero(expression) {
        return true;
    }
    let ast::Expr::Literal(literal) = expression else {
        return false;
    };
    matches!(literal.kind(), ast::LiteralKind::Bool(false)) || literal.syntax().text() == "\"\""
}

pub(crate) fn unit_variant_ask(expr: &ast::Expr, name: &str) -> Option<Ask> {
    let ast::Expr::PathExpr(path_expr) = expr else {
        return None;
    };
    let path = path_expr.path()?;
    if path
        .segment()
        .and_then(|segment| segment.name_ref())
        .is_none_or(|written| written.text() != name)
        || !standard_variant_path(&path, name)
    {
        return None;
    }
    let expected_item = match name {
        "None" => StandardItem::OptionNone,
        _ => return None,
    };
    Some(item(path_expr, expected_item))
}

fn standard_variant_path(path: &ast::Path, name: &str) -> bool {
    let Some(parent) = path.qualifier() else {
        return true;
    };
    let expected_parent = match name {
        "Some" | "None" => "Option",
        "Ok" | "Err" => "Result",
        _ => return false,
    };
    parent
        .segment()
        .and_then(|segment| segment.name_ref())
        .is_some_and(|written| written.text() == expected_parent)
}

pub(crate) fn same_written_name(expression: &ast::Expr, name: &str) -> bool {
    matches!(crate::tail_position::unparenthesized(expression.clone()), Some(ast::Expr::PathExpr(path))
        if path.path().and_then(|path| path.segment()).and_then(|segment| segment.name_ref())
            .is_some_and(|written| written.text() == name))
}

pub(crate) fn two_arms(matching: &ast::MatchExpr) -> Option<(ast::MatchArm, ast::MatchArm)> {
    let list = matching.match_arm_list()?;
    list.r_curly_token()?;
    let mut arms = list.arms();
    let first = arms.next()?;
    let second = arms.next()?;
    (arms.next().is_none()
        && first.guard().is_none()
        && second.guard().is_none()
        && !crate::pattern_sites::conditional(&first)
        && !crate::pattern_sites::conditional(&second))
    .then_some((first, second))
}

pub(crate) fn match_range(matching: &ast::MatchExpr) -> Option<TextRange> {
    crate::pattern_sites::match_range(matching)
}
