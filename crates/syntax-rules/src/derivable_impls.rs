use ra_ap_syntax::{AstNode, SyntaxNode, ast::{self, HasName}};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::derivable_impls",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

fn standard_default(implementation: &ast::Impl) -> bool {
    let Some(trait_path) = implementation.trait_() else { return false };
    let path = trait_path.syntax().text().to_string().replace(' ', "");
    matches!(path.as_str(), "Default" | "std::default::Default" | "core::default::Default")
}

fn default_literal(body: &str) -> bool {
    let compact = body.chars().filter(|character| !character.is_whitespace()).collect::<String>();
    compact.starts_with("{Self{") && !compact.contains(';') && !compact.contains('(')
        && compact.contains(":")
        && compact.split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
            .any(|word| matches!(word, "false" | "0" | "None"))
}

fn methods(list: &ast::AssocItemList) -> impl Iterator<Item = ast::Fn> + use<> {
    list.assoc_items().filter_map(|item| match item {
        ast::AssocItem::Fn(function) => Some(function),
        ast::AssocItem::Const(_) | ast::AssocItem::MacroCall(_) | ast::AssocItem::TypeAlias(_) => None,
    })
}

fn local_default_shadows(node: &SyntaxNode) -> bool {
    let Some(scope) = node.ancestors().find(|ancestor| ast::ItemList::can_cast(ancestor.kind())) else {
        return true;
    };
    scope.children().any(|child| {
        if ast::Trait::cast(child.clone())
            .and_then(|item| item.name())
            .is_some_and(|name| name.text() == "Default")
        {
            return true;
        }
        let Some(import) = ast::Use::cast(child) else { return false };
        import.syntax().descendants().filter_map(ast::UseTree::cast).any(|tree| {
            if tree.star_token().is_some() { return true; }
            let imported = if let Some(rename) = tree.rename() {
                rename.name().is_some_and(|name| name.text() == "Default")
            } else {
                tree.path().and_then(|path| path.segment())
                    .and_then(|segment| segment.name_ref())
                    .is_some_and(|name| name.text() == "Default")
            };
            if !imported { return false; }
            let path = tree.path().map(|path| path.syntax().text().to_string()).unwrap_or_default();
            !matches!(path.as_str(), "std::default::Default" | "core::default::Default")
        })
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let implementation = ast::Impl::cast(node.clone())?;
    if !standard_default(&implementation) { return None; }
    if local_default_shadows(node) { return None; }
    let list = implementation.assoc_item_list()?;
    if list.assoc_items().count() != 1 { return None; }
    let methods = methods(&list).collect::<Vec<_>>();
    if methods.len() != 1 || methods[0].name()?.text() != "default" { return None; }
    let body = methods[0].body()?;
    let text = body.syntax().text().to_string();
    if !default_literal(&text) { return None; }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "this implementation can be derived",
    })
}

#[cfg(test)]
#[path = "tests/derivable_impls.rs"]
mod tests;
