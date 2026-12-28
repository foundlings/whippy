//! Repeated conditions in a written if/else-if chain.
use ra_ap_syntax::{AstNode, SyntaxKind, ast};
use std::collections::{HashMap, HashSet};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ifs_same_cond",
    groups: &["clippy::all", "clippy::correctness", "clippy::default"],
    default: Level::Deny,
};

// A later expression may be skipped, so require a condition without writes,
// macros or calls. Method calls need stronger mutability evidence.
pub(crate) fn stable(expression: &ast::Expr) -> bool {
    use ast::Expr;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "other expression forms need more evidence"
    )]
    match expression {
        Expr::Literal(_) | Expr::PathExpr(_) => true,
        Expr::FieldExpr(field) => field.expr().is_some_and(|inner| stable(&inner)),
        Expr::ParenExpr(paren) => paren.expr().is_some_and(|inner| stable(&inner)),
        Expr::PrefixExpr(prefix) => {
            prefix.op_kind().is_some_and(|op| op != ast::UnaryOp::Deref)
                && prefix.expr().is_some_and(|inner| stable(&inner))
        },
        Expr::BinExpr(binary) => {
            binary
                .op_kind()
                .is_some_and(|op| !matches!(op, ast::BinaryOp::Assignment { .. }))
                && binary.lhs().is_some_and(|inner| stable(&inner))
                && binary.rhs().is_some_and(|inner| stable(&inner))
        },
        _ => false,
    }
}

fn key(condition: &ast::Expr) -> Vec<(SyntaxKind, String)> {
    condition
        .syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| (token.kind(), token.text().to_owned()))
        .collect()
}

pub fn check(branch: &ast::IfExpr, candidates: &mut Vec<Candidate>) {
    if branch.syntax().parent().and_then(ast::IfExpr::cast).is_some_and(|parent| {
        matches!(parent.else_branch(), Some(ast::ElseBranch::IfExpr(next)) if next == *branch)
    }) {
        return;
    }
    let mut first = HashMap::new();
    let mut reported = HashSet::new();
    let mut next = Some(branch.clone());
    while let Some(current) = next {
        next = match current.else_branch() {
            Some(ast::ElseBranch::IfExpr(other)) => Some(other),
            Some(ast::ElseBranch::Block(_)) | None => None,
        };
        if let Some(condition) = current.condition()
            && stable(&condition)
        {
            let range = condition.syntax().text_range();
            let condition = key(&condition);
            if let Some(&original) = first.get(&condition) {
                if reported.insert(original) {
                    candidates.push(Candidate {
                        lint: &LINT,
                        range: original,
                        message: "these `if` branches have the same condition",
                    });
                }
            } else {
                first.insert(condition, range);
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/ifs_same_cond.rs"]
mod tests;
