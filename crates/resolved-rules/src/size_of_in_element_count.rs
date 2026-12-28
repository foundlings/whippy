use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::size_of_in_element_count",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

pub const MESSAGE: &str = "found a count of bytes instead of a count of elements";

use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_evidence::PointerCheck;
use crate::pointer_site::{Site, call_name, ungroup};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let expression = ast::Expr::cast(node.clone())?;
    let arguments = if let ast::Expr::CallExpr(call) = expression {
        if !matches!(
            call_name(&call)?.text(),
            "copy"
                | "copy_nonoverlapping"
                | "swap_nonoverlapping"
                | "slice_from_raw_parts"
                | "slice_from_raw_parts_mut"
                | "from_raw_parts"
                | "from_raw_parts_mut"
        ) {
            return None;
        }
        call.arg_list()?
    } else if let ast::Expr::MethodCallExpr(call) = expression {
        if !matches!(
            call.name_ref()?.text(),
            "copy_to"
                | "copy_from"
                | "copy_to_nonoverlapping"
                | "copy_from_nonoverlapping"
                | "add"
                | "wrapping_add"
                | "sub"
                | "wrapping_sub"
                | "offset"
                | "wrapping_offset"
        ) {
            return None;
        }
        call.arg_list()?
    } else {
        return None;
    };
    let last = arguments.args().last()?;
    let count = ungroup(last)?;
    count
        .syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .any(|call| {
            call_name(&call).is_some_and(|name| matches!(name.text(), "size_of" | "size_of_val"))
        })
        .then(|| {
            Site::new(
                node,
                count.syntax(),
                PointerCheck::ByteCount,
                &LINT,
                MESSAGE,
            )
        })
}

#[path = "tests/size_of_in_element_count.rs"]
#[cfg(test)]
mod tests;
