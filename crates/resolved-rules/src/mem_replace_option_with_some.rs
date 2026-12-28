use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mem_replace_option_with_some",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    if !crate::memory_init::supports_msrv(node, (1, 31, 0)) {
        return None;
    }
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
    let ast::Expr::CallExpr(some) = src.clone() else {
        return None;
    };
    let ast::Expr::PathExpr(ctor) = some.expr()? else {
        return None;
    };
    if ctor.path()?.segment()?.name_ref()?.text() != "Some" || some.arg_list()?.args().count() != 1
    {
        return None;
    }
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing an `Option` with `Some(..)`",
    );
    site.standard(
        call.expr()?.syntax().text_range(),
        StandardItem::MemoryReplace,
    );
    site.standard(ctor.syntax().text_range(), StandardItem::OptionSome);
    Some(site)
}

#[cfg(test)]
#[path = "tests/mem_replace_option_with_some.rs"]
mod tests;
