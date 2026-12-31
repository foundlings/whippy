use crate::option_transform::{Proof, Site};
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_evidence::StandardVariant;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::if_then_some_else_none",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let expression = ast::IfExpr::cast(node.clone())?;
    if node.parent().and_then(ast::IfExpr::cast).is_some_and(|parent| {
        matches!(parent.else_branch(), Some(ast::ElseBranch::IfExpr(nested)) if nested == expression)
    }) {
        return None;
    }
    let then_branch = expression.then_branch()?;
    let ast::ElseBranch::Block(else_branch) = expression.else_branch()? else {
        return None;
    };
    if !is_variant_tail(&then_branch, "Some")
        || !is_variant_tail(&else_branch, "None")
        || else_branch.stmt_list()?.statements().next().is_some()
        || has_escaping_control_flow(&then_branch)
        || in_macro_definition(node)
        || in_const_context(node)
    {
        return None;
    }
    let some = variant_path(&then_branch)?;
    let none = variant_path(&else_branch)?;
    Site::new(
        node,
        &LINT,
        "this could be simplified with `bool::then`",
        [
            Proof::variant(&some, StandardVariant::OptionSome),
            Proof::variant(&none, StandardVariant::OptionNone),
        ],
    )
    .with_minimum(node, (1, 50))
}

fn is_variant_tail(block: &ast::BlockExpr, expected: &str) -> bool {
    variant_path(block)
        .and_then(|path| path.path()?.segment()?.name_ref())
        .is_some_and(|name| name.text() == expected)
}

fn variant_path(block: &ast::BlockExpr) -> Option<ast::PathExpr> {
    match block.tail_expr()? {
        ast::Expr::CallExpr(call) => ast::PathExpr::cast(call.expr()?.syntax().clone()),
        ast::Expr::PathExpr(path) => Some(path),
        _ => None,
    }
}

fn has_escaping_control_flow(branch: &ast::BlockExpr) -> bool {
    branch.syntax().descendants().any(|node| {
        let inside_closure = node
            .ancestors()
            .skip(1)
            .take_while(|ancestor| ancestor != branch.syntax())
            .any(|ancestor| ast::ClosureExpr::can_cast(ancestor.kind()));
        !inside_closure
            && (ast::ReturnExpr::can_cast(node.kind())
                || ast::TryExpr::can_cast(node.kind())
                || ast::AwaitExpr::can_cast(node.kind())
                || ast::YieldExpr::can_cast(node.kind()))
    })
}

fn in_macro_definition(node: &SyntaxNode) -> bool {
    node.ancestors()
        .any(|ancestor| ast::MacroRules::can_cast(ancestor.kind()))
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::Fn::cast(ancestor.clone()).is_some_and(|function| function.const_token().is_some())
            || ast::BlockExpr::cast(ancestor.clone())
                .is_some_and(|block| block.const_token().is_some())
            || ast::ClosureExpr::cast(ancestor.clone())
                .is_some_and(|closure| closure.const_token().is_some())
            || ancestor.kind() == ra_ap_syntax::SyntaxKind::CONST
            || ancestor.kind() == ra_ap_syntax::SyntaxKind::STATIC
    })
}

#[cfg(test)]
#[path = "tests/if_then_some_else_none.rs"]
mod tests;
