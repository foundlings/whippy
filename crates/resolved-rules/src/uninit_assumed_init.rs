use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::uninit_assumed_init",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "assume_init" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::CallExpr(uninit) = call.receiver()? else {
        return None;
    };
    let callee = uninit.expr()?;
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "assuming uninitialized memory is initialized",
    );
    site.standard(
        callee.syntax().text_range(),
        StandardItem::MaybeUninitUninit,
    );
    site.standard(call.syntax().text_range(), StandardItem::AssumeInit);
    site.unsafe_uninit(call.syntax().text_range());
    Some(site)
}

#[cfg(test)]
#[path = "tests/uninit_assumed_init.rs"]
mod tests;
