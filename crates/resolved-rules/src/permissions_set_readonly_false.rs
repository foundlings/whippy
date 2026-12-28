use whippy_candidate::Candidate;

use crate::file_options::{Site, Value, bool_value, only_arg};
use ra_ap_syntax::{AstNode, ast};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::permissions_set_readonly_false",
    groups: &["clippy::suspicious", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.name_ref()?.text() != "set_readonly" || bool_value(only_arg(call)?) != Value::False {
        return None;
    }
    Some(Site::permission(
        Candidate {
            lint: &LINT,
            range: call.syntax().text_range(),
            message: "call to `set_readonly` with argument `false`",
        },
        call.receiver()?.syntax().text_range(),
    ))
}

#[cfg(test)]
#[path = "tests/permissions_set_readonly_false.rs"]
mod tests;
