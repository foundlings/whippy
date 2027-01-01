use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::used_underscore_items",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        use ra_ap_syntax::ast;
        let reference = match node.kind() {
            SyntaxKind::METHOD_CALL_EXPR => ast::MethodCallExpr::cast(node.clone())?.name_ref()?,
            SyntaxKind::PATH_EXPR => ast::PathExpr::cast(node.clone())?
                .path()?
                .segment()?
                .name_ref()?,
            SyntaxKind::RECORD_EXPR => ast::RecordExpr::cast(node.clone())?
                .path()?
                .segment()?
                .name_ref()?,
            _ => return None,
        };
        let text = reference.text();
        let name = text.strip_prefix("r#").unwrap_or(&text);
        if !name.starts_with('_')
            || name.starts_with("__")
            || node
                .ancestors()
                .filter_map(ast::Impl::cast)
                .any(|i| crate::trait_impl::automatically_derived(&i))
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            ask: crate::ask(node.text_range(), Want::UnderscoreItemUse),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.ask.span, self.ask.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "used underscore-prefixed item",
            })
    }
}

#[cfg(test)]
#[path = "tests/used_underscore_items.rs"]
mod tests;
