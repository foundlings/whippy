use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, IndexArgument, IndexedCollection, Indexing, RangeEnd, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_slicing",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    index: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let borrow = ast::RefExpr::cast(node.clone())?;
        if borrow.mut_token().is_some() {
            return None;
        }
        let ast::Expr::IndexExpr(index) = borrow.expr()? else {
            return None;
        };
        Some(Self {
            range: code_range(node),
            index: index.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.index, Want::Indexing)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.ask();
        let Answer::Indexing(Some(Indexing {
            collection,
            argument,
        })) = facts.answer(ask.span, ask.want)?
        else {
            return None;
        };
        if !matches!(collection, IndexedCollection::SliceOrVec)
            || !matches!(
                argument,
                IndexArgument::Range {
                    start: None,
                    end: RangeEnd::Unbounded
                }
            )
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "redundant slicing of the entire range",
        })
    }
}

#[cfg(test)]
#[path = "tests/redundant_slicing.rs"]
mod tests;
