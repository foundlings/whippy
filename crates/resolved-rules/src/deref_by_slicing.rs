use crate::{ask, code_range};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::RangeItem};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, SliceDeref, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::deref_by_slicing",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    borrow_range: TextRange,
    base: String,
    mutable: bool,
    outer_mutable: bool,
    postfix: bool,
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let borrow = ast::RefExpr::cast(node.clone())?;
        let ast::Expr::IndexExpr(index) = borrow.expr()? else {
            return None;
        };
        let ast::Expr::RangeExpr(range) = index.index()? else {
            return None;
        };
        if range.start().is_some() || range.end().is_some() {
            return None;
        }
        let base = index.base()?;
        let mut expression = node.clone();
        while let Some(paren) = expression
            .parent()
            .filter(|n| ast::ParenExpr::can_cast(n.kind()))
        {
            expression = paren;
        }
        let parent = expression.parent()?;
        let outer_mutable =
            ast::RefExpr::cast(parent.clone()).is_some_and(|b| b.mut_token().is_some());
        let postfix = ast::MethodCallExpr::can_cast(parent.kind())
            || ast::IndexExpr::can_cast(parent.kind())
            || ast::FieldExpr::can_cast(parent.kind());
        Some(Self {
            range: code_range(&expression),
            borrow_range: code_range(node),
            base: base.syntax().text().to_string(),
            mutable: borrow.mut_token().is_some(),
            outer_mutable,
            postfix,
        })
    }
    pub fn asks(&self, output: &mut Vec<whippy_evidence::Ask>) {
        output.push(ask(self.borrow_range, Want::SliceDeref));
    }
    fn prefix(&self, facts: &Facts) -> Option<(&'static str, usize)> {
        let q = ask(self.borrow_range, Want::SliceDeref);
        let Answer::SliceDeref(Some(kind)) = facts.answer(q.span, q.want)? else {
            return None;
        };
        let borrow = if self.mutable { "&mut " } else { "&" };
        match *kind {
            SliceDeref::Container { depth } => Some((borrow, usize::from(depth) + 1)),
            SliceDeref::Reborrow { depth } => Some((borrow, usize::from(depth))),
            SliceDeref::Shared { depth } if self.mutable || self.outer_mutable => {
                Some((borrow, usize::from(depth)))
            },
            SliceDeref::Shared { depth } if depth > 1 => Some(("", usize::from(depth) - 1)),
            SliceDeref::Shared { .. } => None,
        }
    }
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.prefix(facts)?;
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "slicing when dereferencing would work",
        })
    }
    pub fn replacement(&self, facts: &Facts) -> Option<String> {
        let (borrow, stars) = self.prefix(facts)?;
        let text = format!("{borrow}{}{}", "*".repeat(stars), self.base);
        Some(if self.postfix {
            format!("({text})")
        } else {
            text
        })
    }
}
