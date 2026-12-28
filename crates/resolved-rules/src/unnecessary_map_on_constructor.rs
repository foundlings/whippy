use crate::{
    extraction::ungroup,
    option_transform::{Container, Proof, Site, constructor, one, path},
};
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_map_on_constructor",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = call.name_ref()?;
    if !matches!(method.text(), "map" | "map_err") {
        return None;
    }
    path(one(call)?)?;
    let receiver = ungroup(call.receiver()?)?;
    let ast::Expr::CallExpr(written) = &receiver else {
        return None;
    };
    if matches!(one(written)?, ast::Expr::MacroExpr(_)) {
        return None;
    }

    let constructor = constructor(receiver)?;
    let variant = constructor.path()?.segment()?.name_ref()?;
    let (container, variant) = match (method.text(), variant.text()) {
        ("map", "Some") => (Container::Option, StandardItem::OptionSome),
        ("map", "Ok") => (Container::Result, StandardItem::ResultOk),
        ("map_err", "Err") => (Container::Result, StandardItem::ResultErr),
        _ => return None,
    };
    Some(Site::new(
        call.syntax(),
        &LINT,
        "unnecessary mapping on a standard constructor",
        [
            Proof::method(call, container),
            Proof::item(&constructor, variant),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/unnecessary_map_on_constructor.rs"]
mod tests;
