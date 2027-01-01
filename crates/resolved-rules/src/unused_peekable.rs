use crate::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_peekable",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    identifier: TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        let ast::Pat::IdentPat(binding) = statement.pat()? else {
            return None;
        };
        if node.next_sibling().is_none()
            || matches!(statement.initializer()?, ast::Expr::MacroExpr(_))
        {
            return None;
        }
        let name = binding.name()?;
        let range = statement.syntax().text_range();
        Some(Self {
            range,
            identifier: name.syntax().text_range(),
            question: ask(range, Want::UnusedPeekable),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(self.question.span, self.question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.identifier,
                message: "`peek` never called on `Peekable` iterator",
            })
    }
}
