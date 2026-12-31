use crate::string_sites::{self, Requirement, Site as StringSite};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, StringFact, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::string_add",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    range: TextRange,
    inner: StringSite,
    same_local: Option<Ask>,
}

#[cfg(test)]
#[path = "tests/string_add.rs"]
mod tests;

fn direct_local(expression: ast::Expr) -> Option<ast::Expr> {
    let expression = string_sites::peel(expression)?;
    matches!(&expression, ast::Expr::PathExpr(_)).then_some(expression)
}

fn same_local(binary: &ast::BinExpr, left: &ast::Expr) -> Option<Ask> {
    let mut parent = binary.syntax().parent()?;
    while ast::ParenExpr::cast(parent.clone()).is_some() {
        parent = parent.parent()?;
    }
    let assignment = ast::BinExpr::cast(parent)?;
    if !matches!(
        assignment.op_kind()?,
        ast::BinaryOp::Assignment { op: None }
    ) {
        return None;
    }
    let target = direct_local(assignment.lhs()?)?;
    let source = direct_local(left.clone())?;
    Some(crate::ask(
        target.syntax().text_range(),
        Want::SameLocal(crate::span(source.syntax().text_range())),
    ))
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let binary = ast::BinExpr::cast(node.clone())?;
        if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Add) {
            return None;
        }
        let left = string_sites::peel(binary.lhs()?)?;
        if matches!(
            &left,
            ast::Expr::FieldExpr(_) | ast::Expr::IndexExpr(_) | ast::Expr::PrefixExpr(_)
        ) {
            return None;
        }
        let range = binary.syntax().text_range();
        let same_local = same_local(&binary, &left);
        let inner = StringSite::new(
            &LINT,
            range,
            "you added something to a string. Consider using `String::push_str()` instead",
            [Requirement::Fact(
                left.syntax().text_range(),
                StringFact::OwnedString,
            )],
        );
        Some(Self {
            range,
            inner,
            same_local,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.inner.questions().chain(self.same_local)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        self.inner.check(facts)
    }

    #[must_use]
    pub fn is_self_assignment(&self, facts: &Facts) -> bool {
        self.same_local
            .is_some_and(|ask| facts.holds(ask.span, ask.want))
    }

    #[must_use]
    pub fn range(&self) -> TextRange {
        self.range
    }
}
