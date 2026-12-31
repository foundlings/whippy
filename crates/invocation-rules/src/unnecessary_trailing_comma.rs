use ra_ap_syntax::{AstNode, TextRange, SyntaxKind, ast};
use whippy_candidate::Candidate;
use whippy_evidence::Origin;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_trailing_comma",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub(crate) fn lower(call: &ast::MacroCall) -> Option<TextRange> {
    let name = call.path()?.segment()?.name_ref()?;
    if name.text() != "println" {
        return None;
    }
    let close = call.token_tree()?.syntax().last_token()?;
    if !matches!(close.text(), ")" | "]" | "}") {
        return None;
    }
    let mut comma = close.prev_token()?;
    if comma.kind() == SyntaxKind::WHITESPACE && !comma.text().contains('\n') {
        comma = comma.prev_token()?;
    }
    if comma.kind() != SyntaxKind::COMMA {
        return None;
    }
    let previous = comma.prev_token()?;
    let start = if previous.kind() == SyntaxKind::WHITESPACE {
        if previous.text().contains('\n') {
            return None;
        }
        previous.text_range().start()
    } else {
        comma.text_range().start()
    };
    Some(TextRange::new(start, close.text_range().start()))
}

pub(crate) fn check(range: Option<TextRange>, origin: Origin, path: &str) -> Option<Candidate> {
    let range = range.filter(|_| crate::standard(origin, path, &["println"]))?;
    Some(Candidate {
        lint: &LINT,
        range,
        message: "unnecessary trailing comma",
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_trailing_comma.rs"]
mod tests;
