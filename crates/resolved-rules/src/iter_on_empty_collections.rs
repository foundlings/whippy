//! Detect written iterator calls on empty arrays and standard `None` values.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::iter_on_empty_collections",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            return Self::method(&call).into_iter().collect();
        }
        let Some(macro_call) = ast::MacroCall::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(name) = macro_call.path().and_then(|path| path.segment()).and_then(|s| s.name_ref()) else {
            return Vec::new();
        };
        if !matches!(name.text(), "assert_eq" | "debug_assert_eq") {
            return Vec::new();
        }
        let Some(tree) = macro_call.token_tree() else {
            return Vec::new();
        };
        let base = tree.syntax().text_range().start();
        let parsed = ast::Expr::parse(&format!("f{}", tree.syntax().text()), ra_ap_syntax::Edition::CURRENT);
        let ast::Expr::CallExpr(wrapper) = parsed.tree() else {
            return Vec::new();
        };
        wrapper.arg_list().into_iter().flat_map(|args| args.args()).flat_map(|argument| {
            argument.syntax().descendants().filter_map(ast::MethodCallExpr::cast).filter_map(move |call| {
                let site = Self::method(&call)?;
                let range = call.syntax().text_range().checked_sub(1.into())?.checked_add(base)?;
                Some(Self { range, ..site })
            })
        }).collect()
    }

    fn method(call: &ast::MethodCallExpr) -> Option<Self> {
        let name = call.name_ref()?;
        if !matches!(name.text(), "iter" | "iter_mut" | "into_iter") {
            return None;
        }
        let receiver = call.receiver()?;
        let empty_array = matches!(&receiver, ast::Expr::ArrayExpr(array) if array.elements().next().is_none());
        if !empty_array && !matches!(receiver, ast::Expr::PathExpr(_)) {
            return None;
        }
        Some(Self { range: call.syntax().text_range() })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(crate::span(self.range), Want::EmptyIterator)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(facts.answer(crate::span(self.range), Want::EmptyIterator)?, Answer::Holds(true)) {
            return None;
        }
        Some((Candidate { lint: &LINT, range: self.range, message: "called an iterator method on an empty collection" }, crate::SourceEdit { range: self.range, replacement: "std::iter::empty()".to_owned() }))
    }
}
