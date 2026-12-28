use whippy_candidate::Candidate;

use crate::file_options::{Site, only_arg, unparenthesized};
use ra_ap_syntax::{AstNode, AstToken, ast};
use whippy_evidence::{FileIo, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::non_octal_unix_permissions",
    groups: &["clippy::correctness", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Deny,
};

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "Only call syntax can set permission bits here"
)]
pub(crate) fn lower(expr: &ast::Expr) -> Option<Site> {
    let arg = match expr {
        ast::Expr::MethodCallExpr(call)
            if matches!(call.name_ref()?.text(), "mode" | "set_mode") =>
        {
            only_arg(call)?
        },
        ast::Expr::CallExpr(call) => {
            let ast::Expr::PathExpr(path) = call.expr()? else {
                return None;
            };
            if path.path()?.segment()?.name_ref()?.text() != "from_mode" {
                return None;
            }
            only_arg(call)?
        },
        _ => return None,
    };
    let range = arg.syntax().text_range();
    let ast::Expr::Literal(literal) = unparenthesized(arg)? else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let written = number.text();
    if written.starts_with("0o") || written.starts_with("0b") {
        return None;
    }
    Some(Site::semantic(
        Candidate {
            lint: &LINT,
            range,
            message: "using a non-octal value to set unix file permissions",
        },
        expr.syntax().text_range(),
        Want::FileIo(FileIo::UnixMode),
    ))
}

#[cfg(test)]
#[path = "tests/non_octal_unix_permissions.rs"]
mod tests;
