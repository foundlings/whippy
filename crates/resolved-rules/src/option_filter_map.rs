use crate::{
    extraction::ungroup,
    option_transform::{Container, Proof, Site, closure, empty_blocks, forwards, one},
};
use ra_ap_syntax::{AstNode, ast, ast::HasArgList};
use whippy_evidence::StandardItem;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::option_filter_map",
    groups: &["clippy::all", "clippy::complexity", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

fn operation(expression: ast::Expr, name: &str, standard: StandardItem) -> Option<Proof> {
    if let ast::Expr::PathExpr(path) = expression {
        return Some(Proof::item(&path, standard));
    }
    let (binding, body) = closure(expression)?;
    let ast::Expr::MethodCallExpr(method) = empty_blocks(body)? else {
        return None;
    };
    if method.name_ref()?.text() != name || method.arg_list()?.args().next().is_some() {
        return None;
    }
    forwards(binding, method.receiver()?)?;
    Some(Proof::item(&method, standard))
}

fn sites(call: &ast::MethodCallExpr) -> Option<[Option<Site>; 2]> {
    if call.name_ref()?.text() != "map" {
        return None;
    }
    let ast::Expr::MethodCallExpr(filter) = ungroup(call.receiver()?)? else {
        return None;
    };
    let name = filter.name_ref()?;
    if name.text() != "filter" {
        return None;
    }
    let site = |outer, inner| {
        let predicate = operation(one(&filter)?, "is_some", StandardItem::OptionIsSome)?;
        let mapping = operation(one(call)?, "unwrap", StandardItem::OptionUnwrap)?;
        Some(
            Site::new(
                call.syntax(),
                &LINT,
                "filtering for Some followed by unwrap",
                [outer, inner, predicate, mapping],
            )
            .starting_at(&name),
        )
    };
    Some([
        site(
            Proof::method(call, Container::Option),
            Proof::method(&filter, Container::Option),
        ),
        site(
            Proof::item(call, StandardItem::IteratorMethod),
            Proof::item(&filter, StandardItem::IteratorMethod),
        ),
    ])
}

pub fn lower(call: &ast::MethodCallExpr) -> impl Iterator<Item = Site> + use<> {
    sites(call).into_iter().flatten().flatten()
}

#[cfg(test)]
#[path = "tests/option_filter_map.rs"]
mod tests;
