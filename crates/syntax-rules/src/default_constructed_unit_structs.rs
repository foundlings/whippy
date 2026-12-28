use ra_ap_syntax::{AstNode, SyntaxNode, ast::{self, HasAttrs, HasName}};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::default_constructed_unit_structs",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

fn unit_names(root: &SyntaxNode) -> Vec<String> {
    root.descendants().filter_map(ast::Struct::cast)
        .filter(|item| item.field_list().is_none())
        .filter(|item| item.attrs().any(|attribute| {
            attribute.as_simple_call().is_some_and(|(name, arguments)| {
                name == "derive" && arguments.text().to_string().contains("Default")
            })
        }))
        .filter_map(|item| item.name())
        .filter_map(|name| name.ident_token())
        .map(|name| crate::identifier(&name))
        .collect()
}

fn has_inherent_default(root: &SyntaxNode, type_name: &str) -> bool {
    root.descendants().filter_map(ast::Impl::cast).any(|implementation| {
        implementation.trait_().is_none()
            && implementation.self_ty().is_some_and(|ty| ty.syntax().text().to_string().trim() == type_name)
            && implementation.assoc_item_list().is_some_and(|list| {
                list.assoc_items().any(|item| match item {
                    ast::AssocItem::Fn(function) => function.name().is_some_and(|name| name.text() == "default"),
                    ast::AssocItem::Const(_) | ast::AssocItem::MacroCall(_) | ast::AssocItem::TypeAlias(_) => false,
                })
            })
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    let root = node.ancestors().last()?;
    let units = unit_names(&root);
    if units.is_empty() { return None; }
    let callee = call.expr()?;
    let text = callee.syntax().text().to_string();
    if !text.ends_with("::default") { return None; }
    let target = text.rsplit("::").nth(1)?.trim();
    let type_name = if target == "Self" {
        node.ancestors().filter_map(ast::Impl::cast).find_map(|implementation| {
            implementation.self_ty().map(|ty| ty.syntax().text().to_string())
        })?
    } else {
        target.to_owned()
    };
    let type_name = type_name.trim();
    if !units.iter().any(|name| name == type_name) || has_inherent_default(&root, type_name) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: call.syntax().text_range(),
        message: "use of default to construct a unit struct",
    })
}

#[cfg(test)]
#[path = "tests/default_constructed_unit_structs.rs"]
mod tests;
