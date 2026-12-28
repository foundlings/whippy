use crate::{
    extraction::ungroup,
    option_transform::{Container, Proof, Site, constructor, one},
};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::or_then_unwrap",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

fn sites(call: &ast::MethodCallExpr) -> Option<[Site; 2]> {
    if call.name_ref()?.text() != "unwrap" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::MethodCallExpr(fallback) = ungroup(call.receiver()?)? else {
        return None;
    };
    let name = fallback.name_ref()?;
    if name.text() != "or" {
        return None;
    }
    let receiver = fallback.receiver()?;
    let value = constructor(one(&fallback)?)?;
    Some(
        [
            (Container::Option, StandardItem::OptionSome),
            (Container::Result, StandardItem::ResultOk),
        ]
        .map(|(container, variant)| {
            Site::new(
                call.syntax(),
                &LINT,
                "use unwrap_or for this explicit successful fallback",
                [
                    Proof::method(call, container),
                    Proof::method(&fallback, container),
                    Proof::unadjusted(&receiver, container),
                    Proof::item(&value, variant),
                ],
            )
            .starting_at(&name)
        }),
    )
}

pub fn lower(call: &ast::MethodCallExpr) -> impl Iterator<Item = Site> + use<> {
    sites(call).into_iter().flatten()
}

#[cfg(test)]
#[path = "tests/or_then_unwrap.rs"]
mod tests;
