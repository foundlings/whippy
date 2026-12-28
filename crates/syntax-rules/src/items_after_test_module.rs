//! Written test modules that precede ordinary members of their module.
use ra_ap_syntax::{
    AstNode, SourceFile, SyntaxNode,
    ast::{self, HasAttrs, HasModuleItem},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::items_after_test_module",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let items = match node.kind() {
        kind if SourceFile::can_cast(kind) => SourceFile::cast(node.clone())?.items(),
        kind if ast::ItemList::can_cast(kind) => ast::ItemList::cast(node.clone())?.items(),
        _ => return None,
    };
    let mut test_module = None;
    let mut following_item = false;
    let mut saw_test_module = false;
    for item in items {
        if let ast::Item::Module(module) = item {
            let is_test = module.item_list().is_some()
                && module.attrs().any(|attr| crate::is_test_cfg(&attr));
            if is_test && saw_test_module {
                return None;
            }
            saw_test_module |= is_test;
            test_module = (is_test
                && !module
                    .attrs()
                    .any(|attr| attr.simple_name().as_deref() == Some("cfg_attr")))
            .then_some(module);
            following_item = false;
        } else if item
            .attrs()
            .any(|attr| attr.simple_name().as_deref() == Some("test"))
        {
            test_module = None;
            following_item = false;
        } else if !crate::has_cfg_attribute(item.syntax())
            && !matches!(item, ast::Item::MacroCall(_))
        {
            following_item = true;
        }
    }
    let module = test_module.filter(|_| following_item)?;
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(module.syntax())?,
        message: "items after a test module",
    })
}

#[cfg(test)]
#[path = "tests/items_after_test_module.rs"]
mod tests;
