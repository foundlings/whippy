use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::RangeItem};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, IndexArgument, IndexedCollection, Indexing, RangeEnd, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::deref_by_slicing",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    index: TextRange,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let borrow = ast::RefExpr::cast(node.clone())?;
        let index = ast::IndexExpr::cast(borrow.expr()?.syntax().clone())?;
        if !full_range(&index.index()?) {
            return None;
        }
        let base = index.base()?;
        let base_text = base.syntax().text().to_string();
        let prefix = if borrow.mut_token().is_some() { "&mut *" } else { "&*" };
        Some(Self {
            range: code_range(node),
            index: index.syntax().text_range(),
            replacement: format!("{prefix}{base_text}"),
        })
    }

    pub fn asks(&self, output: &mut Vec<whippy_evidence::Ask>) {
        output.push(ask(self.index, Want::Indexing));
    }

    #[must_use]
    pub fn check(&self, facts: &whippy_evidence::Facts) -> Option<Candidate> {
        let indexing = ask(self.index, Want::Indexing);
        let Answer::Indexing(Some(Indexing { collection, argument })) =
            facts.answer(indexing.span, indexing.want)?
        else {
            return None;
        };
        if !matches!(collection, IndexedCollection::SliceOrVec | IndexedCollection::StringLike)
            || !matches!(argument, IndexArgument::Range { start: None, end: RangeEnd::Unbounded })
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "slicing when dereferencing would work",
        })
    }

    #[must_use]
    pub fn replacement(&self) -> &str {
        &self.replacement
    }
}

fn full_range(expression: &ast::Expr) -> bool {
    let mut current = expression.clone();
    while let ast::Expr::ParenExpr(paren) = &current {
        let Some(inner) = paren.expr() else { return false };
        current = inner;
    }
    matches!(current, ast::Expr::RangeExpr(range) if range.start().is_none() && range.end().is_none())
}
