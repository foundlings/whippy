use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_c_str_literals",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode, edition_2021_or_later: bool) -> Option<Candidate> {
    if !edition_2021_or_later {
        return None;
    }
    if !crate::msrv::supports_at(node, (1, 77)) {
        return None;
    }
    let call = ast::MethodCallExpr::cast(node.clone())?;
    if call.name_ref()?.text() != "as_ptr" {
        return None;
    }
    let receiver = call.receiver()?;
    let ast::Expr::Literal(literal) = receiver else {
        return None;
    };
    if !matches!(
        literal.kind()?,
        ast::LiteralKind::ByteString(_) | ast::LiteralKind::String(_)
    ) {
        return None;
    }
    let text = literal.syntax().text().to_string();
    (cooked(&text) && nul_terminated(&text)).then_some(Candidate {
        lint: &LINT,
        range: literal.syntax().text_range(),
        message: "manually constructing a nul-terminated string",
    })
}

fn cooked(literal: &str) -> bool {
    literal.starts_with("b\"") || literal.starts_with('"')
}

fn nul_terminated(literal: &str) -> bool {
    let Some(body) = literal.strip_suffix('"') else {
        return false;
    };
    if body.ends_with('\0') {
        return true;
    }
    ["\\0", "\\x00"].iter().any(|suffix| {
        if !body.ends_with(suffix) {
            return false;
        }
        let backslashes = body
            .bytes()
            .rev()
            .skip(suffix.len().saturating_sub(1))
            .take_while(|byte| *byte == b'\\')
            .count();
        backslashes % 2 == 1
    })
}

#[path = "tests/manual_c_str_literals.rs"]
#[cfg(test)]
mod tests;
