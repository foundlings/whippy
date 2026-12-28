use ra_ap_syntax::{
    AstNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::{item_span, method_signature::output};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::self_named_constructors",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(function: &ast::Fn, type_name: &str) -> Option<Candidate> {
    let name = function.name()?;
    let name = name.text();
    let lowercase = type_name.to_lowercase();
    if function.async_token().is_some()
        || function.gen_token().is_some()
        || function.param_list()?.self_param().is_some()
        || (name != lowercase && name.replace('_', "") != lowercase)
    {
        return None;
    }
    let result = output(function)?;
    if !result
        .syntax()
        .descendants()
        .filter_map(ast::PathType::cast)
        .any(|ty| {
            let exposed = !ty
                .syntax()
                .ancestors()
                .take_while(|node| node != function.syntax())
                .any(|node| ast::ImplTraitType::can_cast(node.kind()));
            exposed
                && ty
                    .path()
                    .and_then(|path| path.as_single_name_ref())
                    .is_some_and(|name| name.text() == "Self" || name.text() == type_name)
        })
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: item_span(function.syntax())?,
        message: "constructor has the same name as the type",
    })
}

#[cfg(test)]
#[path = "tests/self_named_constructors.rs"]
mod tests;
