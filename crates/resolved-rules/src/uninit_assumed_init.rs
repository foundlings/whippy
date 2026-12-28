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
    if safe_written_result(node) {
        return None;
    }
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

fn safe_written_result(node: &ra_ap_syntax::SyntaxNode) -> bool {
    let Some(local) = node.ancestors().find_map(ast::LetStmt::cast) else {
        return false;
    };
    let Some(written) = local.ty() else {
        return false;
    };
    let type_text = written.syntax().text().to_string();
    if type_text.trim() == "()" || type_text.contains("MaybeUninit") {
        return true;
    }
    if let Some((_, length)) = type_text.rsplit_once(';')
        && length.trim().trim_end_matches(']').trim() == "0"
    {
        return true;
    }
    let Some(source) = written
        .syntax()
        .ancestors()
        .find_map(ast::SourceFile::cast)
    else {
        return false;
    };
    source
        .syntax()
        .descendants()
        .filter_map(ast::Union::cast)
        .any(|item| {
            item.name().is_some_and(|name| type_text.contains(name.text()))
                && item
                    .syntax()
                    .text()
                    .to_string()
                    .contains("()")
        })
}

#[cfg(test)]
#[path = "tests/uninit_assumed_init.rs"]
mod tests;
