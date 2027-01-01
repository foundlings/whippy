//! String literals that can be written as byte strings before byte conversion.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::string_lit_as_bytes",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

const MAX_BYTE_STRING_LENGTH: usize = 32;

/// Finds a written literal conversion and returns its byte-string replacement.
#[must_use]
pub fn check(node: &SyntaxNode) -> Option<(Candidate, String)> {
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let name = call.name_ref()?;
    let method = name.text();
    let (literal, owned) = if method == "as_bytes" {
        let receiver = call.receiver()?;
        let ast::Expr::Literal(literal) = receiver else {
            return None;
        };
        if call
            .syntax()
            .parent()
            .and_then(ast::MatchExpr::cast)
            .and_then(|matching| matching.expr())
            .is_some_and(|expression| expression.syntax() == call.syntax())
        {
            return None;
        }
        (literal, false)
    } else if method == "into_bytes" {
        let receiver = call.receiver()?;
        let ast::Expr::MethodCallExpr(conversion) = receiver else {
            return None;
        };
        if !matches!(conversion.name_ref()?.text(), "to_owned" | "to_string")
            || conversion.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let receiver = conversion.receiver()?;
        let ast::Expr::Literal(literal) = receiver else {
            return None;
        };
        (literal, true)
    } else {
        return None;
    };

    let ast::LiteralKind::String(string) = literal.kind() else {
        return None;
    };
    let decoded = string.value().ok()?;
    if !decoded.is_ascii() || decoded.len() > MAX_BYTE_STRING_LENGTH {
        return None;
    }
    let spelling = literal.syntax().text().to_string();
    let replacement = if owned {
        format!("b{spelling}.to_vec()")
    } else {
        format!("b{spelling}")
    };
    Some((
        Candidate {
            lint: &LINT,
            range: crate::item_span(node)?,
            message: if owned {
                "calling `into_bytes()` on a string literal"
            } else {
                "calling `as_bytes()` on a string literal"
            },
        },
        replacement,
    ))
}

#[cfg(test)]
#[path = "tests/string_lit_as_bytes.rs"]
mod tests;
