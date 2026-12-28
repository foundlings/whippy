use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

#[derive(Clone, Copy)]
pub struct StatementValue {
    pub range: TextRange,
}

impl StatementValue {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let statement = ast::ExprStmt::cast(node.clone())?;
        let expression = statement.expr()?;
        Some(Self {
            range: expression.syntax().text_range(),
        })
    }
}

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "unused_must_use",
    groups: &["unused"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
pub fn question(site: StatementValue) -> Ask {
    Ask {
        span: site.range,
        want: Want::MustUse,
    }
}

#[must_use]
pub fn check(site: StatementValue, facts: &Facts) -> Option<Candidate> {
    let asked = question(site);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "unused result of a type flagged as `#[must_use]`",
    })
}
