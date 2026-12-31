//! Repeated conditions in a written if/else-if chain.
use ra_ap_syntax::{
    AstNode, Direction, SyntaxKind, ast,
    ast::{HasArgList, HasName},
};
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

fn repeated_contains(expression: &ast::Expr) -> bool {
    use ast::Expr;
    let Expr::MethodCallExpr(call) = expression else {
        return false;
    };

    call.name_ref()
        .is_some_and(|name| name.text() == "contains")
        && call.arg_list().is_some_and(|args| {
            let mut arguments = args.args();
            matches!(arguments.next(), Some(Expr::Literal(_))) && arguments.next().is_none()
        })
        && call.receiver().is_some_and(|receiver| {
            let Expr::PathExpr(path) = receiver else {
                return false;
            };
            let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
                return false;
            };
            !string_name_is_shadowed(expression) && immutable_string_local(expression, name.text())
        })
}

fn string_name_is_shadowed(expression: &ast::Expr) -> bool {
    expression
        .syntax()
        .ancestors()
        .filter(|scope| {
            ast::SourceFile::can_cast(scope.kind())
                || ast::ItemList::can_cast(scope.kind())
                || ast::StmtList::can_cast(scope.kind())
        })
        .flat_map(|scope| scope.children())
        .any(|item| {
            let shadows_type = ast::Struct::cast(item.clone())
                .and_then(|item| item.name())
                .is_some_and(|name| name.text() == "String")
                || ast::Enum::cast(item.clone())
                    .and_then(|item| item.name())
                    .is_some_and(|name| name.text() == "String")
                || ast::TypeAlias::cast(item.clone())
                    .and_then(|item| item.name())
                    .is_some_and(|name| name.text() == "String");
            let shadows_import = ast::Use::cast(item).is_some_and(|item| {
                let written = item.syntax().text().to_string();
                written.contains("String") && !written.contains("std::string::String")
            });
            shadows_type || shadows_import
        })
}

fn immutable_string_local(expression: &ast::Expr, name: &str) -> bool {
    let Some(branch) = expression.syntax().ancestors().find_map(ast::IfExpr::cast) else {
        return false;
    };
    let Some(statement) = branch.syntax().ancestors().find(|node| {
        node.parent()
            .is_some_and(|parent| ast::StmtList::can_cast(parent.kind()))
    }) else {
        return false;
    };
    for previous in statement.siblings(Direction::Prev).skip(1) {
        let Some(local) = ast::LetStmt::cast(previous) else {
            continue;
        };
        let Some(pattern) = local.pat() else {
            continue;
        };
        let binds_name = pattern
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .any(|binding| {
                binding
                    .name()
                    .is_some_and(|identifier| identifier.text() == name)
            });
        if !binds_name {
            continue;
        }
        if !matches!(pattern, ast::Pat::IdentPat(ref binding) if binding.mut_token().is_none()) {
            return false;
        }
        let Some(initializer) = local.initializer() else {
            return false;
        };
        let written = initializer.syntax().text().to_string();
        return !written.starts_with("&mut ")
            && (written.starts_with("String::from(")
                || written.starts_with("std::string::String::from("));
    }
    false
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
            && (stable(&condition) || repeated_contains(&condition))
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
