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
        if !matches!(
            node.kind(),
            SyntaxKind::PATH_EXPR | SyntaxKind::METHOD_CALL_EXPR
        ) {
            return None;
        }
        if node.ancestors().any(|ancestor| {
            matches!(
                ancestor.kind(),
                SyntaxKind::MACRO_CALL | SyntaxKind::MACRO_DEF | SyntaxKind::MACRO_RULES
            )
        }) {
            return None;
        }
        let name = if let Some(call) = ra_ap_syntax::ast::MethodCallExpr::cast(node.clone()) {
            call.name_ref()?.text().to_owned()
        } else {
            let path = ra_ap_syntax::ast::PathExpr::cast(node.clone())?.path()?;
            path.segment()?.name_ref()?.text().to_owned()
        };
        let name = name.strip_prefix("r#").unwrap_or(&name);
        (name.starts_with('_') && !name.starts_with("__")).then(|| Self {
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
        facts.holds(self.ask.span, self.ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "used underscore-prefixed item",
        })
    }
}

#[cfg(test)]
#[path = "tests/used_underscore_items.rs"]
mod tests;
