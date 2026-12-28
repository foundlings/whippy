//! Shared syntax helpers for direct `Option` and `Result` control flow.
use crate::pattern_sites::{ask, holds, unparenthesized, variant_pattern_name};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::{HasArgList, HasName}};
use whippy_evidence::{Ask, Facts, StandardItem, StandardVariant, Want};

pub(crate) fn variant(pattern: &ast::Pat, variant: StandardVariant) -> Ask {
    ask(pattern, Want::StandardVariant(variant))
}

pub(crate) fn item(node: &impl AstNode, item: StandardItem) -> Ask {
    ask(node, Want::StandardItem(item))
}

pub(crate) fn is_variant_name(pattern: &ast::Pat, expected: &str) -> bool {
    variant_pattern_name(pattern).as_deref() == Some(expected)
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
    Some((binding.name()?.text().to_string(), variant(&ast::Pat::TupleStructPat(tuple),
        match expected { "Some" => StandardVariant::OptionSome, "Ok" => StandardVariant::ResultOk,
            "Err" => StandardVariant::ResultErr, _ => return None })))
}

pub(crate) fn standard_none(pattern: &ast::Pat, facts: &Facts) -> bool {
    is_variant_name(pattern, "None") && holds(facts, variant(pattern, StandardVariant::OptionNone))
}

pub(crate) fn standard_some(pattern: &ast::Pat, facts: &Facts) -> Option<String> {
    let (name, ask) = unwrapped_binding(pattern, "Some")?;
    holds(facts, ask).then_some(name)
}

pub(crate) fn single_variant(pattern: &ast::Pat, expected: &str, variant: StandardVariant) -> Option<Ask> {
    let pattern = unparenthesized(pattern.clone())?;
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return None;
    };
    if !is_variant_name(&ast::Pat::TupleStructPat(tuple.clone()), expected)
        || tuple.fields().count() != 1
    {
        return None;
    }
    Some(crate::pattern_sites::ask(&ast::Pat::TupleStructPat(tuple), Want::StandardVariant(variant)))
}

pub(crate) fn standard_ok(pattern: &ast::Pat, facts: &Facts) -> Option<String> {
    let (name, ask) = unwrapped_binding(pattern, "Ok")?;
    holds(facts, ask).then_some(name)
}

pub(crate) fn standard_err(pattern: &ast::Pat, facts: &Facts) -> Option<String> {
    let (name, ask) = unwrapped_binding(pattern, "Err")?;
    holds(facts, ask).then_some(name)
}

pub(crate) fn constructor_argument(expr: &ast::Expr, name: &str) -> Option<ast::Expr> {
    let ast::Expr::CallExpr(call) = expr else {
        return None;
    };
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let path = callee.path()?;
    if path.segment()?.name_ref()?.text() != name {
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
    if path.segment()?.name_ref()?.text() != name {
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
    if path.segment()?.name_ref()?.text() != name {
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
    matches!(literal.kind(), ast::LiteralKind::Bool(false))
        || literal.syntax().text() == "\"\""
}

pub(crate) fn standard_unit_variant(expr: &ast::Expr, name: &str, facts: &Facts) -> bool {
    let Some(ask) = unit_variant_ask(expr, name) else {
        return false;
    };
    holds(facts, ask)
}

pub(crate) fn unit_variant_ask(expr: &ast::Expr, name: &str) -> Option<Ask> {
    let ast::Expr::PathExpr(path_expr) = expr else {
        return None;
    };
    let path = path_expr.path()?;
    if path.segment().and_then(|segment| segment.name_ref()).is_none_or(|written| written.text() != name) {
        return None;
    }
    let expected_item = match name {
        "None" => StandardItem::OptionNone,
        _ => return None,
    };
    Some(item(path_expr, expected_item))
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
