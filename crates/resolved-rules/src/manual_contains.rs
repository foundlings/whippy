use crate::iterator_map_site::Method;
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_contains",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let method = Method::named(&call, "any")?;
    let iterator = ast::MethodCallExpr::cast(call.receiver()?.syntax().clone())?;
    if iterator.name_ref()?.text() != "iter" {
        return None;
    }
    let closure = ast::ClosureExpr::cast(method.argument()?.syntax().clone())?;
    let parameter = closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let body = closure.body()?;
    let binary = ast::BinExpr::cast(body.syntax().clone())?;
    if binary.op_token()?.text() != "==" {
        return None;
    }
    let left = binary.lhs()?.syntax().text().to_string();
    let right = binary.rhs()?.syntax().text().to_string();
    let left = left.trim().trim_start_matches('*').trim();
    let right = right.trim().trim_start_matches('*').trim();
    ((left == parameter && right != parameter) || (right == parameter && left != parameter))
        .then_some(Candidate {
            lint: &LINT,
            range: call.syntax().text_range(),
            message: "using `contains()` instead of `iter().any()`",
        })
}

#[cfg(test)]
#[path = "tests/manual_contains.rs"]
mod tests;
