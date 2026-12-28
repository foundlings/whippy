use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::ptr_offset_with_cast",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub const MESSAGE: &str = "use of a pointer offset method with a `usize` cast to an `isize`";

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, ungroup};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if !matches!(call.name_ref()?.text(), "offset" | "wrapping_offset")
        || !matches!(
            ungroup(call.arg_list()?.args().next()?)?,
            ast::Expr::CastExpr(_)
        )
    {
        return None;
    }
    Some(Site::new(
        node,
        node,
        PointerCheck::OffsetCast,
        &LINT,
        MESSAGE,
    ))
}

#[path = "tests/ptr_offset_with_cast.rs"]
#[cfg(test)]
mod tests;
