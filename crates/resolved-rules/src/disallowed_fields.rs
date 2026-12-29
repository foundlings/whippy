use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Facts, Type, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::disallowed_fields",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone)]
pub struct Site {
    receiver: TextRange,
    field: TextRange,
    name: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::FieldExpr::cast(node.clone())?;
        Some(Self {
            receiver: expression.expr()?.syntax().text_range(),
            field: expression.name_ref()?.syntax().text_range(),
            name: expression.name_ref()?.text().to_string(),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = whippy_evidence::Ask> {
        [crate::ask(self.receiver, Want::Type)].into_iter()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, settings: &Settings) -> Option<Candidate> {
        let Type::Adt { path, .. } = facts.type_of(crate::ask(self.receiver, Want::Type).span)?
        else {
            return None;
        };
        let full = format!("{path}::{}", self.name);
        settings
            .disallowed_fields
            .iter()
            .any(|restriction| restriction.path == full)
            .then_some(Candidate {
                lint: &LINT,
                range: self.field,
                message: "use of a disallowed field",
            })
    }
}

#[cfg(test)]
#[path = "tests/disallowed_fields.rs"]
mod tests;
