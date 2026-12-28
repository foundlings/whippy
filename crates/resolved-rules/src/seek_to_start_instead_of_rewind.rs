use whippy_candidate::Candidate;

use crate::file_options::Site;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_evidence::{FileIo, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::seek_to_start_instead_of_rewind",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let use_node = call
        .syntax()
        .ancestors()
        .skip(1)
        .find(|node| !ast::ParenExpr::can_cast(node.kind()))?;
    if !ast::ExprStmt::can_cast(use_node.kind()) {
        return None;
    }
    let range = call.syntax().text_range();
    let range_from_method =
        TextRange::new(call.name_ref()?.syntax().text_range().start(), range.end());
    Some(Site::semantic(
        Candidate {
            lint: &LINT,
            range: range_from_method,
            message: "used `seek` to go to the start of the stream",
        },
        range,
        Want::FileIo(FileIo::SeekToStart),
    ))
}

#[cfg(test)]
#[path = "tests/seek_to_start_instead_of_rewind.rs"]
mod tests;
