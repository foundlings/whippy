use ra_ap_syntax::{AstNode, AstToken, SyntaxKind, ast};

#[cfg(test)]
#[path = "tests/forward_vec.rs"]
mod tests;

const MAX_ELEMENTS: usize = 32;

/// Only suggest arrays for bounded, literal-only lists and repeats.
#[must_use]
pub fn replacement(tree: &ast::TokenTree) -> Option<String> {
    let mut parts = tree
        .syntax()
        .children_with_tokens()
        .filter(|part| part.kind() != SyntaxKind::WHITESPACE)
        .take(MAX_ELEMENTS * 2 + 3)
        .map(|part| part.into_token())
        .collect::<Option<Vec<_>>>()?;
    if parts.pop()?.kind() != SyntaxKind::R_BRACK {
        return None;
    }
    let [open, body @ ..] = parts.as_slice() else {
        return None;
    };
    if open.kind() != SyntaxKind::L_BRACK {
        return None;
    }
    let number = |token: &ra_ap_syntax::SyntaxToken| {
        let number = ast::IntNumber::cast(token.clone())?;
        if number.suffix().is_some() {
            return None;
        }
        number.value().ok()
    };
    match body {
        [value, semi, count] if semi.kind() == SyntaxKind::SEMICOLON => {
            number(value)?;
            if !(1..=MAX_ELEMENTS as u128).contains(&number(count)?) {
                return None;
            }
        },
        _ => {
            let mut values = body
                .split(|token| token.kind() == SyntaxKind::COMMA)
                .peekable();
            let mut count = 0;
            while let Some(value) = values.next() {
                if value.is_empty() && count > 0 && values.peek().is_none() {
                    break;
                }
                let [token] = value else { return None };
                number(token)?;
                count += 1;
                if count > MAX_ELEMENTS {
                    return None;
                }
            }
        },
    }
    Some(tree.syntax().text().to_string())
}
