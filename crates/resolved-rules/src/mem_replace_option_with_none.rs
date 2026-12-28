use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mem_replace_option_with_none",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::CallExpr::cast(node.clone())?;
    let list = call.arg_list()?;
    let mut args = list.args();
    let dest = args.next()?;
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
    let ast::Expr::PathExpr(src_path) = src.clone() else {
        return None;
    };
    if src_path.path()?.segment()?.name_ref()?.text() != "None" {
        return None;
    }
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing an `Option` with `None`",
    );
    site.standard(
        call.expr()?.syntax().text_range(),
        StandardItem::MemoryReplace,
    );
    site.standard(src.syntax().text_range(), StandardItem::OptionNone);
    let _ = dest;
    Some(site)
}

#[cfg(test)]
#[path = "tests/mem_replace_option_with_none.rs"]
mod tests;
