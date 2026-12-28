use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_wraps",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(function: &ast::Fn, shadowed: impl Fn(&str) -> bool) -> Option<Candidate> {
    if function.async_token().is_some()
        || function
            .visibility()
            .is_some_and(|vis| vis.visibility_inner().is_none())
    {
        return None;
    }
    let owner = function
        .syntax()
        .parent()
        .as_ref()
        .and_then(ra_ap_syntax::SyntaxNode::parent);
    if owner
        .and_then(ast::Impl::cast)
        .is_some_and(|item| item.trait_().is_some())
    {
        return None;
    }
    let body = crate::function_body(function)?;
    let ast::Type::PathType(output) = function.ret_type()?.ty()? else {
        return None;
    };
    let path = output.path()?;
    let spelling = path.segment()?.name_ref()?;
    let (constructor, message) = match spelling.text() {
        "Option" => (
            "Some",
            "this function's return value is unnecessarily wrapped by `Option`",
        ),
        "Result" => (
            "Ok",
            "this function's return value is unnecessarily wrapped by `Result`",
        ),
        _ => return None,
    };
    if let Some(prefix) = path.qualifier() {
        let prefix = prefix.syntax().text().to_string();
        if prefix.split("::").next().is_some_and(&shadowed)
            || !matches!(
                (prefix.as_str(), constructor),
                ("std::option" | "core::option", "Some") | ("std::result" | "core::result", "Ok")
            )
        {
            return None;
        }
    } else if shadowed(spelling.text()) {
        return None;
    }
    let statements = body.stmt_list()?;
    if body.syntax().descendants().any(|node| {
        ast::TryExpr::can_cast(node.kind())
            || ast::MacroExpr::can_cast(node.kind())
            || ast::ReturnExpr::can_cast(node.kind())
    }) {
        return None;
    }
    if !wrapped(statements.tail_expr()?, constructor, shadowed(constructor)) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(function.syntax())?,
        message,
    })
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "only written wrapper calls and their tail positions are recognized"
)]
fn wrapped(expression: ast::Expr, constructor: &str, shadowed: bool) -> bool {
    match expression {
        ast::Expr::ParenExpr(expression) => expression
            .expr()
            .is_some_and(|value| wrapped(value, constructor, shadowed)),
        ast::Expr::BlockExpr(block) => block
            .stmt_list()
            .as_ref()
            .and_then(ast::StmtList::tail_expr)
            .is_some_and(|value| wrapped(value, constructor, shadowed)),
        ast::Expr::IfExpr(branch) => {
            branch
                .then_branch()
                .as_ref()
                .and_then(ast::BlockExpr::stmt_list)
                .as_ref()
                .and_then(ast::StmtList::tail_expr)
                .is_some_and(|value| wrapped(value, constructor, shadowed))
                && match branch.else_branch() {
                    Some(ast::ElseBranch::Block(block)) => {
                        wrapped(block.into(), constructor, shadowed)
                    },
                    Some(ast::ElseBranch::IfExpr(branch)) => {
                        wrapped(branch.into(), constructor, shadowed)
                    },
                    None => false,
                }
        },
        ast::Expr::CallExpr(call) => {
            let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
                return false;
            };
            let (Some(path), Some(args)) = (callee.path(), call.arg_list()) else {
                return false;
            };
            if args.args().count() != 1 {
                return false;
            }
            let Some(name) = path.segment().as_ref().and_then(ast::PathSegment::name_ref) else {
                return false;
            };
            if name.text() != constructor {
                return false;
            }
            match path.qualifier() {
                None => !shadowed,
                Some(prefix) => matches!(
                    (prefix.syntax().text().to_string().as_str(), constructor),
                    ("std::option::Option" | "core::option::Option", "Some")
                        | ("std::result::Result" | "core::result::Result", "Ok")
                ),
            }
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_wraps.rs"]
mod tests;
