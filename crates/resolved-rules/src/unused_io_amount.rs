use whippy_candidate::Candidate;

use crate::file_options::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::{FileIo, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unused_io_amount",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let message = match call.name_ref()?.text() {
        "read" | "read_vectored" => "read amount is not handled",
        "write" | "write_vectored" => "written amount is not handled",
        _ => return None,
    };
    let mut current = call.syntax().clone();
    for parent in call.syntax().ancestors().skip(1) {
        if let Some(wrapper) = ast::MethodCallExpr::cast(parent.clone()) {
            if wrapper.receiver()?.syntax() != &current
                || !matches!(
                    wrapper.name_ref()?.text(),
                    "unwrap"
                        | "expect"
                        | "unwrap_or"
                        | "unwrap_or_else"
                        | "ok"
                        | "is_ok"
                        | "is_err"
                        | "or_else"
                        | "or"
                )
            {
                return None;
            }
        } else if let Some(statement) = ast::ExprStmt::cast(parent.clone()) {
            statement.semicolon_token()?;
            return Some(site(call, &current, message));
        } else if let Some(branch) = ast::LetExpr::cast(parent.clone()) {
            if branch.expr()?.syntax() == &current
                && wildcard_ok(branch.pat()?)
                && ast::IfExpr::can_cast(parent.parent()?.kind())
                && block_expression(&parent.parent()?)
            {
                return Some(site(call, &parent, message));
            }
            return None;
        } else if let Some(branch) = ast::MatchExpr::cast(parent.clone()) {
            if branch.expr()?.syntax() == &current
                && block_expression(&parent)
                && ignored_match(&branch)
            {
                return Some(site(call, &current, message));
            }
            return None;
        } else if !matches!(
            ast::Expr::cast(parent.clone()),
            Some(
                ast::Expr::AwaitExpr(_)
                    | ast::Expr::TryExpr(_)
                    | ast::Expr::ParenExpr(_)
            )
        ) {
            return None;
        }
        current = parent;
    }
    None
}

fn block_expression(node: &SyntaxNode) -> bool {
    node.parent().is_some_and(|parent| {
        ast::StmtList::can_cast(parent.kind())
            || ast::ExprStmt::cast(parent).is_some_and(|stmt| stmt.semicolon_token().is_some())
    })
}

fn wildcard_ok(pat: ast::Pat) -> bool {
    let ast::Pat::TupleStructPat(pat) = pat else {
        return false;
    };
    let Some(name) = pat.path().and_then(|path| path.segment()?.name_ref()) else {
        return false;
    };
    let mut fields = pat.fields();
    name.text() == "Ok"
        && matches!(
            fields.next(),
            Some(ast::Pat::WildcardPat(_) | ast::Pat::RestPat(_))
        )
        && fields.next().is_none()
}

fn error(pat: ast::Pat) -> bool {
    let ast::Pat::TupleStructPat(pat) = pat else {
        return false;
    };
    pat.path()
        .and_then(|path| path.segment()?.name_ref())
        .is_some_and(|name| name.text() == "Err")
        && pat.fields().count() == 1
}

fn ignored_match(branch: &ast::MatchExpr) -> bool {
    let Some(list) = branch.match_arm_list() else {
        return false;
    };
    let mut arms = list.arms();
    let (Some(first), Some(second), None) = (arms.next(), arms.next(), arms.next()) else {
        return false;
    };
    if [&first, &second]
        .into_iter()
        .any(|arm| arm.guard().is_some() || arm.expr().is_none_or(no_fallthrough))
    {
        return false;
    }
    let (Some(first), Some(second)) = (first.pat(), second.pat()) else {
        return false;
    };
    (wildcard_ok(first.clone()) && error(second.clone())) || (wildcard_ok(second) && error(first))
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only inspect diverging macros and transparent blocks"
)]
fn no_fallthrough(mut expr: ast::Expr) -> bool {
    loop {
        match expr {
            ast::Expr::BlockExpr(block) if block.statements().next().is_none() => {
                let Some(tail) = block.tail_expr() else {
                    return false;
                };
                expr = tail;
            },
            ast::Expr::MacroExpr(invocation) => {
                return invocation
                    .macro_call()
                    .and_then(|call| call.path()?.segment()?.name_ref())
                    .is_some_and(|name| matches!(name.text(), "panic" | "unreachable"));
            },
            _ => return false,
        }
    }
}

fn site(call: &ast::MethodCallExpr, node: &SyntaxNode, message: &'static str) -> Site {
    Site::semantic(
        Candidate {
            lint: &LINT,
            range: node.text_range(),
            message,
        },
        call.syntax().text_range(),
        Want::FileIo(FileIo::Amount),
    )
}

#[cfg(test)]
#[path = "tests/unused_io_amount.rs"]
mod tests;
