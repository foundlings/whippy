use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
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
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let name = node.ancestors().find_map(|ancestor| {
            if let Some(item) = ast::Struct::cast(ancestor.clone()) {
                return item.name().filter(|name| name.text() == "Error");
            }
            if let Some(item) = ast::Enum::cast(ancestor.clone()) {
                return item.name().filter(|name| name.text() == "Error");
            }
            if let Some(item) = ast::Union::cast(ancestor.clone()) {
                return item.name().filter(|name| name.text() == "Error");
            }
            ast::TypeAlias::cast(ancestor)
                .and_then(|item| item.name())
                .filter(|name| name.text() == "Error")
        })?;
        let item = name.syntax().parent()?;
        let visibility = item.children().find_map(ast::Visibility::cast)?;
        if matches!(visibility.kind(), ast::VisibilityKind::PubSelf) {
            return None;
        }
        Some(Self {
            range: name.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        vec![crate::ask(self.range, Want::ImplementsError)]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = crate::ask(self.range, Want::ImplementsError);
        facts.holds(question.span, question.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "exported type named `Error` implements `Error`",
        })
    }
}
