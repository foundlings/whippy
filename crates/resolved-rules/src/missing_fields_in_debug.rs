//! Manual Debug implementations that omit fields from named structs.
use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_fields_in_debug",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    implementation: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let implementation = ast::Impl::cast(node.clone())?;
        implementation.trait_()?;
        if !implementation
            .syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
            .any(|call| {
                call.name_ref()
                    .is_some_and(|name| name.text() == "debug_struct")
            })
        {
            return None;
        }
        if implementation
            .syntax()
            .ancestors()
            .any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
        {
            return None;
        }
        Some(Self {
            range: TextRange::new(
                implementation.impl_token()?.text_range().start(),
                node.text_range().end(),
            ),
            implementation: node.text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.implementation, Want::MissingDebugFields)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.ask().span, Want::MissingDebugFields),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "manual `Debug` impl does not include all fields",
        })
    }
}

#[cfg(test)]
#[path = "tests/missing_fields_in_debug.rs"]
mod tests;
