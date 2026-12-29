use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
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
        ast::AssocItem::Const(_) | ast::AssocItem::MacroCall(_) | ast::AssocItem::TypeAlias(_) => {
            None
        },
    })
}

fn local_serde_binding(node: &SyntaxNode) -> bool {
    node.ancestors()
        .filter(|scope| {
            ast::ItemList::can_cast(scope.kind()) || ast::SourceFile::can_cast(scope.kind())
        })
        .any(|scope| {
            scope.children().any(|child| {
                if ast::Module::cast(child.clone())
                    .and_then(|module| module.name())
                    .is_some_and(|name| name.text() == "serde")
                {
                    return true;
                }
                if let Some(external) = ast::ExternCrate::cast(child.clone()) {
                    let renamed_local_crate = external.rename().is_some_and(|rename| {
                        rename.name().is_some_and(|name| name.text() == "serde")
                            && external
                                .name_ref()
                                .is_some_and(|name| name.text() != "serde")
                    });
                    if renamed_local_crate {
                        return true;
                    }
                }
                ast::Use::cast(child).is_some_and(|import| {
                    import
                        .syntax()
                        .descendants()
                        .filter_map(ast::UseTree::cast)
                        .any(|tree| {
                            if tree.star_token().is_some() {
                                return true;
                            }
                            if tree.use_tree_list().is_some() {
                                return false;
                            }
                            if let Some(rename) = tree.rename() {
                                let source = tree
                                    .path()
                                    .map(|path| path.syntax().text().to_string().replace(' ', ""));
                                return rename.name().is_some_and(|name| name.text() == "serde")
                                    && !source
                                        .as_deref()
                                        .is_some_and(|path| matches!(path, "serde" | "::serde"));
                            }
                            let Some(path) = tree.path() else {
                                return false;
                            };
                            let source = path.syntax().text().to_string().replace(' ', "");
                            source != "serde"
                                && source != "::serde"
                                && path
                                    .segment()
                                    .and_then(|segment| segment.name_ref())
                                    .is_some_and(|name| name.text() == "serde")
                        })
                })
            })
        })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let implementation = ast::Impl::cast(node.clone())?;
    let trait_path = implementation
        .trait_()?
        .syntax()
        .text()
        .to_string()
        .replace(' ', "");
    if trait_path.split('<').next() != Some("serde::de::Visitor") {
        return None;
    }
    if local_serde_binding(node) {
        return None;
    }
    let list = implementation.assoc_item_list()?;
    let mut visitor = None;
    for method in methods(&list) {
        match method.name()?.text() {
            "visit_str" => return None,
            "visit_string" => visitor = Some(method),
            _ => {},
        }
    }
    let method = visitor?;
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(method.syntax())?,
        message: "implement visit_str together with visit_string",
    })
}

#[cfg(test)]
#[path = "tests/serde_api.rs"]
mod tests;
