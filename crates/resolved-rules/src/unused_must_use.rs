use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

#[derive(Clone, Copy)]
pub struct StatementValue {
    pub range: TextRange,
    call: Option<Ask>,
}

impl StatementValue {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let statement = ast::ExprStmt::cast(node.clone())?;
        let expression = statement.expr()?;
        Some(Self {
            range: expression.syntax().text_range(),
            call: matches!(
                expression,
                ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)
            )
            .then(|| crate::ask(expression.syntax().text_range(), Want::MustUseFunction)),
        })
    }
}

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "unused_must_use",
    groups: &["unused"],
    default: whippy_levels::Level::Warn,
};

pub fn questions(site: StatementValue) -> impl Iterator<Item = Ask> {
    std::iter::once(crate::ask(site.range, Want::MustUseType)).chain(site.call)
}

pub fn check(site: StatementValue, facts: &Facts) -> impl Iterator<Item = Candidate> + '_ {
    questions(site).filter_map(move |asked| {
        facts.holds(asked.span, asked.want).then_some(Candidate {
            lint: &LINT,
            range: site.range,
            message: if asked.want == Want::MustUseFunction {
                "unused return value of a function marked `#[must_use]`"
            } else {
                "unused value of a type marked `#[must_use]`"
            },
        })
    })
}

#[cfg(test)]
#[path = "tests/unused_must_use.rs"]
mod tests;
