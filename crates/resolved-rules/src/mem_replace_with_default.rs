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
    let ast::Expr::CallExpr(default) = src else {
        return None;
    };
    let default_fn = default.expr()?;
    let name = default_fn
        .syntax()
        .descendants()
        .filter_map(ast::NameRef::cast)
        .last()?;
    if name.text() != "default" {
        return None;
    }
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing a value with its default value",
    );
    site.standard(
        call.expr()?.syntax().text_range(),
        StandardItem::MemoryReplace,
    );
    site.standard(
        default_fn.syntax().text_range(),
        StandardItem::DefaultMethod,
    );
    site.non_primitive(default.syntax().text_range());
    Some(site)
}

#[cfg(test)]
#[path = "tests/mem_replace_with_default.rs"]
mod tests;
