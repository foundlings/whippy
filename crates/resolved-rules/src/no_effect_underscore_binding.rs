use ra_ap_syntax::ast::HasName;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::no_effect_underscore_binding",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    span: Span,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        let binding = match statement.pat()? {
            ast::Pat::IdentPat(binding)
                if binding.pat().is_none()
                    && binding.ref_token().is_none()
                    && binding.mut_token().is_none() =>
            {
                binding
            },
            _ => return None,
        };
        let name = binding.name()?;
        let spelling = name.text();
        let normalized = spelling.strip_prefix("r#").unwrap_or(spelling);
        if !normalized.starts_with('_') || normalized.starts_with("__") {
            return None;
        }
        statement.initializer()?;
        if statement.let_else().is_some()
            || node.ancestors().any(|ancestor| {
                matches!(
                    ancestor.kind(),
                    ra_ap_syntax::SyntaxKind::MACRO_CALL
                        | ra_ap_syntax::SyntaxKind::MACRO_DEF
                        | ra_ap_syntax::SyntaxKind::MACRO_RULES
                )
            })
        {
            return None;
        }
        Some(Self {
            range: name.syntax().text_range(),
            span: Span {
                start: name.syntax().text_range().start().into(),
                end: name.syntax().text_range().end().into(),
            },
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        Ask {
            span: self.span,
            want: Want::UnusedInertBinding,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.span, Want::UnusedInertBinding) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "binding to `_` prefixed variable with no side-effect",
            },
        )
    }
}

#[cfg(test)]
#[path = "tests/no_effect_underscore_binding.rs"]
mod tests;
