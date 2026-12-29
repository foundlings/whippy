use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mem_replace_with_default",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    if !crate::written_msrv::supports_at(node, (1, 40)) {
        return None;
    }
    let call = ast::CallExpr::cast(node.clone())?;
    if call
        .syntax()
        .parent()
        .is_some_and(|parent| ast::ExprStmt::can_cast(parent.kind()))
    {
        return None;
    }
    let list = call.arg_list()?;
    let mut args = list.args();
    let _dest = args.next()?;
    let src = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    if path.path()?.segment()?.name_ref()?.text() != "replace" {
        return None;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only written calls and shared empty borrowed values are candidates"
    )]
    let borrowed = match &src {
        ast::Expr::CallExpr(default)
            if default.arg_list()?.args().next().is_none()
                && matches!(default.expr()?, ast::Expr::PathExpr(_)) =>
        {
            false
        },
        ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::String(_)) => {
            true
        },
        ast::Expr::RefExpr(reference)
            if reference.mut_token().is_none() && reference.raw_token().is_none() =>
        {
            let ast::Expr::ArrayExpr(array) = reference.expr()? else {
                return None;
            };
            let ast::ArrayExprKind::ElementList(mut items) = array.kind() else {
                return None;
            };
            if items.next().is_some() {
                return None;
            }
            true
        },
        _ => return None,
    };
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing a value of type `T` with `T::default()`",
    );
    site.standard(
        call.expr()?.syntax().text_range(),
        StandardItem::MemoryReplace,
    );
    let replacement = src.syntax().text_range();
    if borrowed {
        site.default_equivalent_borrow(replacement);
    } else {
        site.default_equivalent(replacement);
    }
    Some(site)
}

#[cfg(test)]
#[path = "tests/mem_replace_with_default.rs"]
mod tests;
