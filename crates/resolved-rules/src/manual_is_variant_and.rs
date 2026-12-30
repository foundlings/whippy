//! Recognize written Boolean map and default extraction on standard variants.
use crate::option_transform::{Container, Proof, Site, one};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::manual_is_variant_and",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub fn lower(call: &ast::MethodCallExpr) -> impl Iterator<Item = Site> {
    lower_inner(call).into_iter().flatten()
}

fn lower_inner(call: &ast::MethodCallExpr) -> Option<[Site; 2]> {
    if call.name_ref()?.text() != "unwrap_or_default" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::MethodCallExpr(map) = call.receiver()? else {
        return None;
    };
    let name = map.name_ref()?;
    if name.text() != "map" {
        return None;
    }
    one(&map)?;
    let receiver = map.receiver()?;
    let site = |container, message| {
        Site::new(
            call.syntax(),
            &LINT,
            message,
            [
                Proof::unadjusted(&receiver, container),
                Proof::named_method(&map, container, "map"),
                Proof::named_method(call, container, "unwrap_or_default"),
                Proof::boolean(call),
            ],
        )
        .starting_at(&name)
        .with_minimum(call.syntax(), (1, 70))
    };
    Some([
        site(
            Container::Option,
            "called `map(<f>).unwrap_or_default()` on an `Option` value",
        )?,
        site(
            Container::Result,
            "called `map(<f>).unwrap_or_default()` on a `Result` value",
        )?,
    ])
}

pub fn comparison(node: &ra_ap_syntax::SyntaxNode) -> impl Iterator<Item = Site> {
    compare_inner(node).into_iter().flatten()
}

fn comparison_order(
    mapped: &ast::Expr,
    variant: &ast::Expr,
) -> Option<(ast::MethodCallExpr, ast::PathExpr)> {
    let ast::Expr::MethodCallExpr(map) = crate::extraction::ungroup(mapped.clone())? else {
        return None;
    };
    if map.name_ref()?.text() != "map"
        || !matches!(
            one(&map)?,
            ast::Expr::PathExpr(_) | ast::Expr::ClosureExpr(_)
        )
    {
        return None;
    }
    let ast::Expr::CallExpr(constructor) = crate::extraction::ungroup(variant.clone())? else {
        return None;
    };
    let ast::Expr::Literal(literal) = one(&constructor)? else {
        return None;
    };
    if !matches!(literal.kind(), ast::LiteralKind::Bool(_)) {
        return None;
    }
    Some((map, crate::option_transform::path(constructor.expr()?)?))
}

fn compare_inner(node: &ra_ap_syntax::SyntaxNode) -> Option<[Site; 2]> {
    use whippy_evidence::StandardItem;

    let comparison = ast::BinExpr::cast(node.clone())?;
    let ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated }) = comparison.op_kind()? else {
        return None;
    };
    let left = comparison.lhs()?;
    let right = comparison.rhs()?;
    let (map, variant) =
        comparison_order(&left, &right).or_else(|| comparison_order(&right, &left))?;
    let receiver = map.receiver()?;
    if matches!(
        crate::extraction::ungroup(receiver.clone())?,
        ast::Expr::MacroExpr(_)
    ) {
        return None;
    }
    let site = |container, constructor, message, minimum| {
        Site::new(
            node,
            &LINT,
            message,
            [
                Proof::unadjusted(&receiver, container),
                Proof::named_method(&map, container, "map"),
                Proof::item(&variant, constructor),
            ],
        )
        .with_minimum(node, (1, minimum))
    };
    let (option_message, result_message, option_minimum) = if negated {
        ("called `.map() != Some()`", "called `.map() != Ok()`", 82)
    } else {
        ("called `.map() == Some()`", "called `.map() == Ok()`", 70)
    };
    Some([
        site(
            Container::Option,
            StandardItem::OptionSome,
            option_message,
            option_minimum,
        )?,
        site(
            Container::Result,
            StandardItem::ResultOk,
            result_message,
            70,
        )?,
    ])
}
