use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use crate::format_calls::{Check, question};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::explicit_write",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: whippy_levels::Level::Warn,
};

const MESSAGE: &str = "explicit write to a standard stream followed by `.unwrap()`";

pub(crate) fn macro_check(call: &ast::MacroCall) -> Option<Check> {
    let method = ast::MethodCallExpr::cast(call.syntax().parent()?.parent()?)?;
    let range = unwrap(&method)?;
    Some(Check {
        lint: &LINT,
        message: MESSAGE,
        range,
        evidence: Some(ask(range)),
    })
}

fn unwrap(call: &ast::MethodCallExpr) -> Option<TextRange> {
    (call.name_ref()?.text() == "unwrap" && call.arg_list()?.args().next().is_none())
        .then(|| call.syntax().text_range())
}

#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<TextRange> {
    let method = ast::MethodCallExpr::cast(node.clone())?;
    let ast::Expr::MethodCallExpr(write) = method.receiver()? else {
        return None;
    };
    (write.name_ref()?.text() == "write_fmt").then_some(unwrap(&method)?)
}

#[must_use]
pub fn ask(range: TextRange) -> Ask {
    question(range, Want::ExplicitWrite)
}

#[must_use]
pub fn check(range: TextRange, facts: &Facts) -> Option<Candidate> {
    facts
        .holds(ask(range).span, Want::ExplicitWrite)
        .then_some(Candidate {
            lint: &LINT,
            range,
            message: MESSAGE,
        })
}

#[cfg(test)]
#[path = "tests/explicit_write.rs"]
mod tests;
