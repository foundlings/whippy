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

fn predicate(call: &ast::MethodCallExpr) -> Option<()> {
    matches!(
        one(call)?,
        ast::Expr::PathExpr(_) | ast::Expr::ClosureExpr(_)
    )
    .then_some(())
}

fn method_receiver(call: &ast::MethodCallExpr, expected: &str) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(receiver) = crate::extraction::ungroup(call.receiver()?)? else {
        return None;
    };
    (receiver.name_ref()?.text() == expected).then_some(receiver)
}

#[must_use]
pub fn predicate_chain(call: &ast::MethodCallExpr) -> Option<Site> {
    let name = call.name_ref()?;
    match name.text() {
        "is_some_and" => {
            one(call)?;
            let ok = method_receiver(call, "ok")?;
            ok.arg_list()?.args().next().is_none().then_some(())?;
            Some(Site::new(
                call.syntax(),
                &LINT,
                "called `.ok().is_some_and(..)` on a `Result` value",
                [
                    Proof::named_method(&ok, Container::Result, "ok"),
                    Proof::named_method(call, Container::Option, "is_some_and"),
                ],
            ))
        },
        "is_some" | "is_none" => {
            call.arg_list()?.args().next().is_none().then_some(())?;
            let filter = method_receiver(call, "filter")?;
            predicate(&filter)?;
            let (query, message) = if name.text() == "is_some" {
                ("is_some", "manual implementation of `Option::is_some_and`")
            } else {
                ("is_none", "manual implementation of `Option::is_none_or`")
            };
            let site = Site::new(
                call.syntax(),
                &LINT,
                message,
                [
                    Proof::named_method(&filter, Container::Option, "filter"),
                    Proof::named_method(call, Container::Option, query),
                ],
            );
            if query == "is_none" {
                site.with_minimum(call.syntax(), (1, 82))
            } else {
                Some(site)
            }
        },
        _ => None,
    }
}

#[must_use]
pub fn predicate_disjunction(none: &ast::MethodCallExpr) -> Option<Site> {
    let owner = none
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))?;
    let disjunction = ast::BinExpr::cast(owner)?;
    if disjunction.op_kind()? != ast::BinaryOp::LogicOp(ast::LogicOp::Or) {
        return None;
    }
    let ast::Expr::MethodCallExpr(left) = crate::extraction::ungroup(disjunction.lhs()?)? else {
        return None;
    };
    let ast::Expr::MethodCallExpr(right) = crate::extraction::ungroup(disjunction.rhs()?)? else {
        return None;
    };
    let some = if &left == none { right } else { left };
    if some.name_ref()?.text() != "is_some_and" {
        return None;
    }
    none.arg_list()?.args().next().is_none().then_some(())?;
    predicate(&some)?;
    let first = crate::option_transform::path(none.receiver()?)?;
    let second = crate::option_transform::path(some.receiver()?)?;
    Site::new(
        disjunction.syntax(),
        &LINT,
        "manual implementation of `Option::is_none_or`",
        [
            Proof::same_local(&first, &second),
            Proof::named_method(none, Container::Option, "is_none"),
            Proof::named_method(&some, Container::Option, "is_some_and"),
        ],
    )
    .with_minimum(disjunction.syntax(), (1, 82))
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

enum Operand {
    Written(ast::PathExpr),
    Expanded(ast::MacroExpr),
}

fn comparison_order(
    mapped: &ast::Expr,
    variant: &ast::Expr,
) -> Option<(ast::MethodCallExpr, Operand)> {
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
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only a written variant constructor establishes the predicate"
    )]
    let constructor = match crate::extraction::ungroup(variant.clone())? {
        ast::Expr::CallExpr(constructor) => constructor,
        ast::Expr::MacroExpr(call) => return Some((map, Operand::Expanded(call))),
        _ => return None,
    };
    let ast::Expr::Literal(literal) = one(&constructor)? else {
        return None;
    };
    if !matches!(literal.kind(), ast::LiteralKind::Bool(_)) {
        return None;
    }
    Some((
        map,
        Operand::Written(crate::option_transform::path(constructor.expr()?)?),
    ))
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
    let site = |container, written, expanded, message, minimum| {
        Site::new(
            node,
            &LINT,
            message,
            [
                Proof::unadjusted(&receiver, container),
                Proof::named_method(&map, container, "map"),
                match &variant {
                    Operand::Written(path) => Proof::item(path, written),
                    Operand::Expanded(call) => Proof::item(call, expanded),
                },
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
            StandardItem::OptionSomeBooleanMacro,
            option_message,
            option_minimum,
        )?,
        site(
            Container::Result,
            StandardItem::ResultOk,
            StandardItem::ResultOkBooleanMacro,
            result_message,
            70,
        )?,
    ])
}
