use ra_ap_syntax::{
    AstNode,
    ast::{self, HasAttrs, HasGenericParams, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};
use crate::{
    item_span,
    method_signature::{bare_name, base_path, exportable, output, same_tokens},
    method_types::WrittenTypes,
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::new_without_default",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(
    function: &ast::Fn,
    implementation: &ast::Impl,
    name: &str,
    types: &WrittenTypes,
) -> Option<Candidate> {
    let node = implementation.syntax();
    let parameters = function.param_list()?;
    if function.name()?.text() != "new"
        || !exportable(function)
        || parameters.self_param().is_some()
        || parameters.params().next().is_some()
        || function.generic_param_list().is_some()
        || function.unsafe_token().is_some()
        || function.async_token().is_some()
        || function.gen_token().is_some()
        || function
            .attrs()
            .chain(implementation.attrs())
            .any(|attr| doc_hidden(&attr))
    {
        return None;
    }
    let result = output(function)?;
    let target = implementation.self_ty()?;
    if bare_name(&result).as_deref() != Some("Self")
        && !same_tokens(result.syntax(), target.syntax())
    {
        return None;
    }
    let declaration = types.declaration(node, name)?;
    if !declaration.exported
        || declaration.derives("Default")
        || declaration.has_attribute("cfg_attr")
        || declaration.attributes.iter().any(doc_hidden)
        || types.implementations(node, name).iter().any(|other| {
            other
                .trait_()
                .as_ref()
                .and_then(base_path)
                .and_then(|path| path.segment()?.name_ref())
                .is_some_and(|name| name.text() == "Default")
        })
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: item_span(function.syntax())?,
        message: "consider adding a `Default` implementation for the type",
    })
}

fn doc_hidden(attribute: &ast::Attr) -> bool {
    attribute.as_simple_call().is_some_and(|(name, tree)| {
        name == "doc" && crate::attribute_arguments::split(&tree).any(|argument| {
            matches!(argument.as_slice(), [element] if element.as_token().is_some_and(|token| token.text() == "hidden"))
        })
    })
}

#[cfg(test)]
#[path = "tests/new_without_default.rs"]
mod tests;
