use crate::trait_impl::{BodyEdit, Location, Site, automatically_derived};
use ra_ap_syntax::{AstNode, ast, ast::HasName};
use whippy_evidence::ImplementationCheck;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::non_canonical_partial_ord_impl",
    groups: &["clippy::suspicious", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(implementation: &ast::Impl) -> Option<Site> {
    if automatically_derived(implementation) {
        return None;
    }
    let mut site = Site::new(
        implementation,
        ImplementationCheck::PartialOrdOnOrd,
        Location::Direct(crate::code_range(implementation.syntax())),
        &LINT,
        "non-canonical implementation of `partial_cmp` on an `Ord` type",
    );
    site.body_edit = body_edit(implementation);
    Some(site)
}

fn body_edit(implementation: &ast::Impl) -> Option<BodyEdit> {
    let method = implementation
        .assoc_item_list()?
        .assoc_items()
        .find_map(|item| {
            let ast::AssocItem::Fn(function) = item else {
                return None;
            };
            (function.name()?.text() == "partial_cmp").then_some(function)
        })?;
    let parameters = method.param_list()?;
    parameters.self_param()?;
    let mut arguments = parameters.params();
    let argument = arguments.next()?;
    if arguments.next().is_some() {
        return None;
    }
    let ast::Pat::IdentPat(binding) = argument.pat()? else {
        return None;
    };
    if binding.pat().is_some() || binding.ref_token().is_some() || binding.mut_token().is_some() {
        return None;
    }
    let name = binding.name()?;
    Some(BodyEdit::Replace(crate::SourceEdit {
        range: method.body()?.syntax().text_range(),
        replacement: format!("{{ Some(self.cmp({})) }}", name.text()),
    }))
}

#[cfg(test)]
#[path = "tests/non_canonical_partial_ord_impl.rs"]
mod tests;
