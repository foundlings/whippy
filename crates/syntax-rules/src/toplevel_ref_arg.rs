//! A top-level explicit ref binding takes ownership before borrowing.
use crate::pattern_sites::unparenthesized;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::toplevel_ref_arg",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: Level::Warn,
};

pub static REF_PATTERNS: Lint<'static> = Lint {
    name: "clippy::ref_patterns",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only parameters and locals can contain a top-level ref binding"
    )]
    let (pattern, message) = match node.kind() {
        ra_ap_syntax::SyntaxKind::PARAM => {
            let parameter = ast::Param::cast(node.clone())?;
            ast::Fn::cast(node.parent()?.parent()?)?.body()?;
            (
                parameter.pat()?,
                "`ref` directly on a function parameter does not prevent taking ownership of the passed argument. Consider using a reference type instead",
            )
        },
        ra_ap_syntax::SyntaxKind::LET_STMT => {
            let local = ast::LetStmt::cast(node.clone())?;
            local.initializer()?;
            (
                local.pat()?,
                "`ref` on an entire `let` pattern is discouraged, take a reference with `&` instead",
            )
        },
        _ => return None,
    };
    let ast::Pat::IdentPat(binding) = unparenthesized(pattern)? else {
        return None;
    };
    binding.ref_token()?;
    if ast::LetStmt::can_cast(node.kind()) && binding.pat().is_some() {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: binding.syntax().text_range(),
        message,
    })
}

#[cfg(test)]
#[path = "tests/toplevel_ref_arg.rs"]
mod tests;
