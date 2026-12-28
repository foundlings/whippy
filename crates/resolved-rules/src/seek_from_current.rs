use whippy_candidate::Candidate;

use crate::file_options::Site;
use ra_ap_syntax::{AstNode, ast};
use whippy_evidence::{FileIo, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::seek_from_current",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Site {
    let range = call.syntax().text_range();
    Site::semantic(
        Candidate {
            lint: &LINT,
            range,
            message: "using `SeekFrom::Current` to start from current position",
        },
        range,
        Want::FileIo(FileIo::SeekFromCurrent),
    )
}

#[cfg(test)]
#[path = "tests/seek_from_current.rs"]
mod tests;
