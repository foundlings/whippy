use crate::ask;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::collection_is_never_read",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    ask: whippy_evidence::Ask,
}

impl Site {
    #[must_use]
    pub fn lower(statement: &ast::LetStmt) -> Option<Self> {
        let ast::Pat::IdentPat(binding) = statement.pat()? else {
            return None;
        };
        let mutable = binding.mut_token().is_some();
        if !mutable {
            let initializer = statement.initializer()?;
            let ast::Expr::MacroExpr(expression) = crate::vector::unparen(initializer)? else {
                return None;
            };
            let call = expression.macro_call()?;
            if crate::vector::vec_macro(call.syntax()).is_none() {
                return None;
            }
        }
        let range = statement.syntax().text_range();
        Some(Self {
            range,
            ask: ask(range, Want::CollectionWriteOnly),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.ask.span, self.ask.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "collection is never read",
        })
    }
}

#[cfg(test)]
#[path = "tests/collection_is_never_read.rs"]
mod tests;
