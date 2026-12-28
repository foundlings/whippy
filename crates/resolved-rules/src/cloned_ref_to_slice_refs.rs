use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasArgList},
};
use whippy_evidence::Want;
use whippy_levels::{Level, Lint};
use crate::ownership_site::{Site, grouped, ungroup};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cloned_ref_to_slice_refs",
    groups: &["clippy::perf", "clippy::all"],
    default: Level::Warn,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let borrow = ast::RefExpr::cast(node.clone())?;
    if borrow.mut_token().is_some() || borrow.raw_token().is_some() {
        return None;
    }
    let ast::Expr::ArrayExpr(array) = ungroup(borrow.expr()?)? else {
        return None;
    };
    let ast::ArrayExprKind::ElementList(mut items) = array.kind() else {
        return None;
    };
    let ast::Expr::MethodCallExpr(call) = ungroup(items.next()?)? else {
        return None;
    };
    if items.next().is_some() || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let name = call.name_ref()?;
    let message = match name.text() {
        "clone" => "unnecessary use of `clone` to create a slice from a reference",
        "to_owned" => "unnecessary use of `to_owned` to create a slice from a reference",
        "to_string" => "unnecessary use of `to_string` to create a slice from a reference",
        "to_vec" => "unnecessary use of `to_vec` to create a slice from a reference",
        "to_path_buf" => "unnecessary use of `to_path_buf` to create a slice from a reference",
        "to_os_string" => "unnecessary use of `to_os_string` to create a slice from a reference",
        _ => return None,
    };
    Some(Site::new(
        call.syntax(),
        &grouped(node),
        &LINT,
        Want::ClonedRefToSliceRefs,
        message,
    ))
}

#[cfg(test)]
#[path = "tests/cloned_ref_to_slice_refs.rs"]
mod tests;
