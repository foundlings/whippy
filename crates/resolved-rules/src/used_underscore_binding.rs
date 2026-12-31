use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::used_underscore_binding",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    range: TextRange,
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let path = ast::PathExpr::cast(node.clone())?;
        let name = path.path()?.segment()?.name_ref()?.text();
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
        facts.holds(self.ask.span, self.ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "used underscore-prefixed binding",
        })
    }
}

#[cfg(test)]
#[path = "tests/used_underscore_binding.rs"]
mod tests;
