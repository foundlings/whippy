use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::redundant_pub_crate",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
enum Kind {
    Function,
    Module,
    Import,
}

pub struct Site {
    pub range: TextRange,
    item: Span,
    kind: Kind,
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn contains_glob(tree: &ast::UseTree) -> bool {
    tree.star_token().is_some()
        || tree
            .use_tree_list()
            .is_some_and(|list| list.use_trees().any(|child| contains_glob(&child)))
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(item) = ast::Item::cast(node.clone()) else {
            return Vec::new();
        };
        if !node
            .parent()
            .is_some_and(|list| ast::ItemList::can_cast(list.kind()))
        {
            return Vec::new();
        }
        let (visibility, end, kind) = match &item {
            ast::Item::Fn(function) => {
                let Some(name) = function.name() else {
                    return Vec::new();
                };
                (
                    function.visibility(),
                    name.syntax().text_range().end(),
                    Kind::Function,
                )
            },
            ast::Item::Module(module) => {
                let (Some(name), Some(_items)) = (module.name(), module.item_list()) else {
                    return Vec::new();
                };
                (
                    module.visibility(),
                    name.syntax().text_range().end(),
                    Kind::Module,
                )
            },
            ast::Item::Use(import) => {
                let Some(tree) = import.use_tree() else {
                    return Vec::new();
                };
                if !contains_glob(&tree) {
                    return Vec::new();
                }
                (
                    import.visibility(),
                    import.syntax().text_range().end(),
                    Kind::Import,
                )
            },
            ast::Item::AsmExpr(_)
            | ast::Item::Const(_)
            | ast::Item::Enum(_)
            | ast::Item::ExternBlock(_)
            | ast::Item::ExternCrate(_)
            | ast::Item::Impl(_)
            | ast::Item::MacroCall(_)
            | ast::Item::MacroDef(_)
            | ast::Item::MacroRules(_)
            | ast::Item::Static(_)
            | ast::Item::Struct(_)
            | ast::Item::Trait(_)
            | ast::Item::TypeAlias(_)
            | ast::Item::Union(_) => return Vec::new(),
        };
        let Some(visibility) = visibility else {
            return Vec::new();
        };
        if !matches!(visibility.kind(), ast::VisibilityKind::PubCrate)
            || visibility
                .visibility_inner()
                .is_some_and(|inner| inner.in_token().is_some())
        {
            return Vec::new();
        }
        let item_range = item.syntax().text_range();
        vec![Self {
            range: TextRange::new(visibility.syntax().text_range().start(), end),
            item: span(item_range),
            kind,
        }]
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: self.item,
            want: Want::RedundantPubCrate,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(
            facts.answer(self.item, Want::RedundantPubCrate),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        let message = match self.kind {
            Kind::Function => "pub(crate) function inside private module",
            Kind::Module => "pub(crate) module inside private module",
            Kind::Import => "pub(crate) import inside private module",
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/redundant_pub_crate.rs"]
mod tests;
