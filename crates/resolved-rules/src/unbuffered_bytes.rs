use whippy_candidate::Candidate;

use crate::file_options::Site;
use ra_ap_syntax::{AstNode, ast::MethodCallExpr, ast::HasArgList};
use whippy_evidence::{FileIo, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unbuffered_bytes",
    groups: &["clippy::perf", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "bytes" || call.arg_list()?.args().next().is_some() {
        return None;
    }
    let range = call.syntax().text_range();
    Some(Site::semantic(
        Candidate {
            lint: &LINT,
            range,
            message: "calling .bytes() is very inefficient when data is not in memory",
        },
        range,
        Want::FileIo(FileIo::UnbufferedBytes),
    ))
}

#[cfg(test)]
#[path = "tests/unbuffered_bytes.rs"]
mod tests;
