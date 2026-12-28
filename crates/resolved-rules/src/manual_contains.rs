use crate::iterator_map_site::Method;
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_contains",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    let method = Method::named(&call, "any")?;
    let iterator = ast::MethodCallExpr::cast(call.receiver()?.syntax().clone())?;
    if iterator.name_ref()?.text() != "iter" {
        return None;
    }
    let closure = ast::ClosureExpr::cast(method.argument()?.syntax().clone())?;
    let pattern = closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let by_reference = pattern.starts_with('&');
    let parameter = pattern.strip_prefix('&').unwrap_or(&pattern).trim();
    let body = closure.body()?;
    let binary = ast::BinExpr::cast(body.syntax().clone())?;
    if binary.op_token()?.text() != "==" {
        return None;
    }
    let left = binary.lhs()?.syntax().text().to_string();
    let right = binary.rhs()?.syntax().text().to_string();
    let left_deref = left.trim_start().starts_with('*');
    let right_deref = right.trim_start().starts_with('*');
    let left = left.trim().trim_start_matches('*').trim();
    let right = right.trim().trim_start_matches('*').trim();
    let left_uses = left
        .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .any(|part| part == parameter);
    let right_uses = right
        .split(|character: char| !character.is_ascii_alphanumeric() && character != '_')
        .any(|part| part == parameter);
    let left_is_item = left == parameter && (by_reference || left_deref);
    let right_is_item = right == parameter && (by_reference || right_deref);
    let other_side = if left_is_item {
        binary.rhs()?
    } else if right_is_item {
        binary.lhs()?
    } else {
        return None;
    };
    if ast::CallExpr::cast(other_side.syntax().clone()).is_some()
        || ast::MethodCallExpr::cast(other_side.syntax().clone()).is_some()
        || other_side.syntax().descendants().any(|node| {
            ast::CallExpr::can_cast(node.kind())
                || ast::MethodCallExpr::can_cast(node.kind())
                || ast::MacroExpr::can_cast(node.kind())
        })
    {
        return None;
    }
    ((left_is_item && !right_uses) || (right_is_item && !left_uses)).then_some(Candidate {
        lint: &LINT,
        range: call.syntax().text_range(),
        message: "using `contains()` instead of `iter().any()`",
    })
}

#[cfg(test)]
#[path = "tests/manual_contains.rs"]
mod tests;
