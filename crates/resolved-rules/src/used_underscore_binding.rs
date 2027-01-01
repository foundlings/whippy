use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::used_underscore_binding",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    range: TextRange,
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !matches!(node.kind(), SyntaxKind::PATH_EXPR | SyntaxKind::FIELD_EXPR) {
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
        if let Some(field) = ast::FieldExpr::cast(node.clone()) {
            let name = field.name_ref()?;
            let text = name.text();
            let name = text.strip_prefix("r#").unwrap_or(text);
            return (name.starts_with('_') && !name.starts_with("__")).then(|| Self {
                range: node.text_range(),
                ask: crate::ask(node.text_range(), Want::UnderscoreBindingUse),
            });
        }
        let path = ast::PathExpr::cast(node.clone())?;
        let path = path.path()?;
        if path.qualifier().is_some() || path.coloncolon_token().is_some() {
            return None;
        }
        let reference = path.segment()?.name_ref()?;
        let text = reference.text();
        let name = text.strip_prefix("r#").unwrap_or(text);
        (name.starts_with('_') && !name.starts_with("__")).then(|| Self {
            range: node.text_range(),
            ask: crate::ask(node.text_range(), Want::UnderscoreBindingUse),
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 1] {
        [self.ask]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.ask.span, self.ask.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "used underscore-prefixed binding",
            })
    }
}

#[cfg(test)]
#[path = "tests/used_underscore_binding.rs"]
mod tests;
