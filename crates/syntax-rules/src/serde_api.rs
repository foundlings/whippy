use ra_ap_syntax::{AstNode, SyntaxNode, ast::{self, HasName}};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::serde_api_misuse",
    groups: &["clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

fn methods(list: &ast::AssocItemList) -> impl Iterator<Item = ast::Fn> + use<> {
    list.assoc_items().filter_map(|item| match item {
        ast::AssocItem::Fn(function) => Some(function),
        ast::AssocItem::Const(_) | ast::AssocItem::MacroCall(_) | ast::AssocItem::TypeAlias(_) => None,
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let implementation = ast::Impl::cast(node.clone())?;
    let trait_path = implementation.trait_()?.syntax().text().to_string().replace(' ', "");
    if trait_path.split('<').next() != Some("serde::de::Visitor") { return None; }
    let root = node.ancestors().last()?;
    if root.descendants().filter_map(ast::Module::cast)
        .any(|module| module.name().is_some_and(|name| name.text() == "serde"))
    { return None; }
    let methods = methods(&implementation.assoc_item_list()?)
        .filter_map(|method| method.name().map(|name| name.text().to_string()))
        .collect::<Vec<_>>();
    if methods.iter().any(|name| name == "visit_str") || !methods.iter().any(|name| name == "visit_string") {
        return None;
    }
    let method = methods(&implementation.assoc_item_list()?)
        .find(|method| method.name().is_some_and(|name| name.text() == "visit_string"))?;
    Some(Candidate {
        lint: &LINT,
        range: method.name()?.syntax().text_range(),
        message: "implement visit_str together with visit_string",
    })
}

#[cfg(test)]
#[path = "tests/serde_api.rs"]
mod tests;
