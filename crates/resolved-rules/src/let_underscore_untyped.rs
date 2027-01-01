use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::let_underscore_untyped",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        if statement.ty().is_some()
            || !matches!(statement.pat(), Some(ast::Pat::WildcardPat(_)))
        {
            return None;
        }
        let value = statement.initializer()?;
        Some(Self {
            range: statement.syntax().text_range(),
            value: value.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.value, Want::UntypedLet)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question().span, Want::UntypedLet)?,
            Answer::Holds(true)
        )
        .then_some(Candidate {
            range: self.range,
            lint: &LINT,
            message: "non-binding `let` without a type annotation",
        })
    }
}
