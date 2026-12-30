//! Public named fields whose written identifiers begin with an underscore.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, MarkerPolicy, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::pub_underscore_fields",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    field: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let field = ast::RecordField::cast(node.clone())?;
        let visibility = field.visibility()?;
        if !matches!(visibility.kind(), ast::VisibilityKind::Pub) {
            return None;
        }
        let structure = node.parent()?.parent().and_then(ast::Struct::cast)?;
        if !matches!(structure.visibility()?.kind(), ast::VisibilityKind::Pub) {
            return None;
        }
        let name = field.name()?;
        let identifier = name.ident_token()?;
        let text = identifier.text();
        if !text.strip_prefix("r#").unwrap_or(text).starts_with('_') {
            return None;
        }
        Some(Self {
            range: TextRange::new(
                visibility.syntax().text_range().start(),
                name.syntax().text_range().end(),
            ),
            field: node.text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self, policy: MarkerPolicy) -> Ask {
        crate::ask(self.field, Want::PublicUnderscoreField(policy))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, policy: MarkerPolicy) -> Option<Candidate> {
        let ask = self.ask(policy);
        facts.holds(ask.span, ask.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "field marked as public but also inferred as unused because it's prefixed with `_`",
        })
    }
}
