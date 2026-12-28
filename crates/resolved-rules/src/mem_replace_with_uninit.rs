use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mem_replace_with_uninit",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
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
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing with uninitialized memory",
    );
    site.standard(
        call.expr()?.syntax().text_range(),
        StandardItem::MemoryReplace,
    );
    if let ast::Expr::CallExpr(inner) = src.clone() {
        if let Some(ast::Expr::PathExpr(callee)) = inner.expr() {
            let name = callee.path()?.segment()?.name_ref()?.text().to_string();
            if name == "uninitialized" {
                site.standard(
                    inner.expr()?.syntax().text_range(),
                    StandardItem::MemoryUninitialized,
                );
                return Some(site);
            }
            if name == "zeroed" {
                site.standard(
                    inner.expr()?.syntax().text_range(),
                    StandardItem::MemoryZeroed,
                );
                site.unsafe_uninit(inner.syntax().text_range());
                return Some(site);
            }
        }
    }
    let ast::Expr::MethodCallExpr(assume) = src else {
        return None;
    };
    if assume.name_ref()?.text() != "assume_init" {
        return None;
    }
    let ast::Expr::CallExpr(uninit) = assume.receiver()? else {
        return None;
    };
    let callee = uninit.expr()?;
    site.standard(
        callee.syntax().text_range(),
        StandardItem::MaybeUninitUninit,
    );
    site.standard(assume.syntax().text_range(), StandardItem::AssumeInit);
    Some(site)
}

#[cfg(test)]
#[path = "tests/mem_replace_with_uninit.rs"]
mod tests;
