use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::error_impl_error",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    message: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let name = node.children().find_map(ast::Name::cast)?;
        if name.text() != "Error" {
            return None;
        }
        let visibility = node.children().find_map(ast::Visibility::cast)?;
        if visibility.syntax().text().to_string().replace(' ', "") == "pub(self)" {
            return None;
        }
        let message = if ast::TypeAlias::can_cast(node.kind()) {
            "exported type alias named `Error` that implements `Error`"
        } else {
            "exported type named `Error` that implements `Error`"
        };
        Some(Self {
            range: name.syntax().text_range(),
            message,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![crate::ask(self.range, Want::ImplementsError)]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = crate::ask(self.range, Want::ImplementsError);
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: self.message,
            })
    }
}
