use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasArgList, HasName},
};
use whippy_evidence::Want;

use crate::{
    ask,
    option_transform::{Container, Proof, Site, empty_blocks},
    unnecessary_map_or::LINT,
};

pub fn lower(call: &ast::MethodCallExpr) -> Vec<Site> {
    let Some(name_ref) = call.name_ref() else {
        return Vec::new();
    };
    let method = name_ref.text().to_string();
    if method != "map_or" && method != "map_or_else" {
        return Vec::new();
    }
    let Some(args) = call.arg_list() else {
        return Vec::new();
    };
    let mut args = args.args();
    let Some(first) = args.next() else {
        return Vec::new();
    };
    let Some(second) = args.next() else {
        return Vec::new();
    };
    if args.next().is_some() {
        return Vec::new();
    }

    let (default, mapping) = if method == "map_or" {
        let Some((_, body)) = ignored_closure(second) else {
            return Vec::new();
        };
        (first, body)
    } else {
        let Some((_, default_body)) = ignored_closure(first) else {
            return Vec::new();
        };
        let Some((_, mapping_body)) = ignored_closure(second) else {
            return Vec::new();
        };
        (default_body, mapping_body)
    };

    let Some(default) = empty_blocks(default) else {
        return Vec::new();
    };
    let Some(mapping) = empty_blocks(mapping) else {
        return Vec::new();
    };
    let name = if method == "map_or" {
        "map_or"
    } else {
        "map_or_else"
    };
    [false, true]
        .into_iter()
        .map(|default_value| {
            let mapping_value = !default_value;
            Site::new(
                call.syntax(),
                &LINT,
                "this `map_or` call can be simplified",
                [
                    Proof::named_method(call, Container::Result, name),
                    Proof::Holds(ask(
                        default.syntax().text_range(),
                        Want::BooleanConstant(default_value),
                    )),
                    Proof::Holds(ask(
                        mapping.syntax().text_range(),
                        Want::BooleanConstant(mapping_value),
                    )),
                ],
            )
            .starting_at(&name_ref)
        })
        .collect()
}

fn ignored_closure(expression: ast::Expr) -> Option<(ast::Pat, ast::Expr)> {
    let (pattern, body) = crate::option_transform::closure(expression)?;
    let ignored = match &pattern {
        ast::Pat::WildcardPat(_) => true,
        ast::Pat::IdentPat(binding) => {
            binding.name().is_some_and(|name| name.text() == "_")
                && binding.ref_token().is_none()
                && binding.pat().is_none()
        },
        _ => false,
    };
    ignored.then_some((pattern, body))
}

#[cfg(test)]
#[path = "tests/unnecessary_map_or_bool.rs"]
mod tests;
