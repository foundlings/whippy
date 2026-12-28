use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::RangeItem};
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
    base: TextRange,
    outer: TextRange,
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
        if !full_range(&index.index()?) {
            return None;
        }
        Some(Self {
            range: code_range(node),
            index: index.syntax().text_range(),
            base: index.base()?.syntax().text_range(),
            outer: node.text_range(),
        })
    }

    pub fn asks(&self, output: &mut Vec<whippy_evidence::Ask>) {
        output.push(ask(self.index, Want::Indexing));
        output.push(ask(self.base, Want::Type));
        output.push(ask(self.outer, Want::Type));
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let indexing_ask = ask(self.index, Want::Indexing);
        let Answer::Indexing(Some(Indexing {
            collection,
            argument,
        })) = facts.answer(indexing_ask.span, indexing_ask.want)?
        else {
            return None;
        };
        let base_ask = ask(self.base, Want::Type);
        let outer_ask = ask(self.outer, Want::Type);
        let same_type = match (
            facts.answer(base_ask.span, base_ask.want),
            facts.answer(outer_ask.span, outer_ask.want),
        ) {
            (Some(Answer::Type(base)), Some(Answer::Type(outer))) => base == outer,
            _ => false,
        };
        if !matches!(collection, IndexedCollection::SliceOrVec)
            || !same_type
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

fn full_range(expression: &ast::Expr) -> bool {
    let mut current = expression.clone();
    while let ast::Expr::ParenExpr(paren) = &current {
        let Some(inner) = paren.expr() else {
            return false;
        };
        current = inner;
    }
    matches!(current, ast::Expr::RangeExpr(range)
        if range.start().is_none() && range.end().is_none())
}

#[cfg(test)]
#[path = "tests/redundant_slicing.rs"]
mod tests;
