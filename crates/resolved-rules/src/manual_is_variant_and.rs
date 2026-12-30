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
