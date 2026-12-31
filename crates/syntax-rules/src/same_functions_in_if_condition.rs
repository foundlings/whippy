//! Adjacent if branches whose complete written conditions repeat a function call.
use ra_ap_syntax::{AstNode, SyntaxKind, ast};
use std::collections::{HashMap, HashSet};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::same_functions_in_if_condition",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

type ConditionKey = Vec<(SyntaxKind, String)>;

fn condition_key(condition: &ast::Expr) -> ConditionKey {
    condition
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| (token.kind(), token.text().to_owned()))
        .collect()
}

fn has_call(condition: &ast::Expr) -> bool {
    condition.syntax().descendants().any(|node| {
        matches!(
            node.kind(),
            SyntaxKind::CALL_EXPR | SyntaxKind::METHOD_CALL_EXPR
        )
    })
}

fn contains_macro(condition: &ast::Expr) -> bool {
    condition
        .syntax()
        .descendants()
        .any(|node| ast::MacroCall::can_cast(node.kind()))
}

fn is_else_clause(branch: &ast::IfExpr) -> bool {
    branch
        .syntax()
        .parent()
        .and_then(ast::IfExpr::cast)
        .is_some_and(|parent| {
            matches!(parent.else_branch(), Some(ast::ElseBranch::IfExpr(next)) if next == *branch)
        })
}

/// Report the first condition in each repeated call group in one if/else-if chain.
pub fn check(branch: &ast::IfExpr, candidates: &mut Vec<Candidate>) {
    if is_else_clause(branch) {
        return;
    }

    let mut first = HashMap::<ConditionKey, ra_ap_syntax::TextRange>::new();
    let mut reported = HashSet::<ConditionKey>::new();
    let mut next = Some(branch.clone());
    while let Some(current) = next {
        next = match current.else_branch() {
            Some(ast::ElseBranch::IfExpr(other)) => Some(other),
            Some(ast::ElseBranch::Block(_)) | None => None,
        };
        let Some(condition) = current.condition() else {
            continue;
        };
        if contains_macro(&condition) || !has_call(&condition) {
            continue;
        }
        let key = condition_key(&condition);
        if let Some(&range) = first.get(&key) {
            if reported.insert(key) {
                candidates.push(Candidate {
                    lint: &LINT,
                    range,
                    message: "these `if` branches have the same function call",
                });
            }
        } else {
            first.insert(key, condition.syntax().text_range());
        }
    }
}

#[cfg(test)]
#[path = "tests/same_functions_in_if_condition.rs"]
mod tests;
