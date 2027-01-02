use ra_ap_syntax::{SyntaxKind, ast};

#[cfg(test)]
#[path = "tests/forward_vec.rs"]
mod tests;

const MAX_ELEMENTS: usize = 32;

/// Rewrites a small literal-only standard `vec!` body to an array body.
///
/// The input is the bracketed token tree contents, such as `[1, 2]` or `[3; 2]`.
#[must_use]
pub fn replacement(tree: &ast::TokenTree) -> Option<String> {
    tree.l_brack_token()?;
    tree.r_brack_token()?;
    let body = tree
        .syntax()
        .text()
        .to_string();
    let body = body.strip_prefix('[')?.strip_suffix(']')?.trim();
    let tokens = tree
        .syntax()
        .children_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| !token.kind().is_trivia())
        .filter(|token| token.text() != "[" && token.text() != "]")
        .collect::<Vec<_>>();
    let parts = tokens
        .iter()
        .map(|token| (token.kind(), token.text().to_string()))
        .collect::<Vec<_>>();
    if parts.len() == 1 && parts[0].0 == SyntaxKind::INT_NUMBER {
        return integer(&parts[0].1).then(|| format!("[{body}]"));
    }
    if parts.len() == 3
        && parts[0].0 == SyntaxKind::INT_NUMBER
        && parts[1].1 == ";"
        && parts[2].0 == SyntaxKind::INT_NUMBER
    {
        let count = decimal(&parts[2].1)?;
        return (count > 0 && count <= MAX_ELEMENTS as u64 && integer(&parts[0].1))
            .then(|| format!("[{body}]"));
    }
    if parts.len() < 3 || parts.len() % 2 == 0 || parts.len() > MAX_ELEMENTS * 2 - 1 {
        return None;
    }
    for (index, (kind, text)) in parts.iter().enumerate() {
        if index % 2 == 0 {
            if *kind != SyntaxKind::INT_NUMBER || !integer(text) {
                return None;
            }
        } else if text != "," {
            return None;
        }
    }
    Some(format!("[{body}]"))
}

fn integer(text: &str) -> bool {
    let digits = text.replace('_', "");
    if digits.is_empty() {
        return false;
    }
    match digits.strip_prefix("0x").or_else(|| digits.strip_prefix("0X")) {
        Some(value) => !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_hexdigit()),
        None => match digits
            .strip_prefix("0b")
            .or_else(|| digits.strip_prefix("0B"))
        {
            Some(value) => !value.is_empty() && value.bytes().all(|byte| matches!(byte, b'0' | b'1')),
            None => match digits
                .strip_prefix("0o")
                .or_else(|| digits.strip_prefix("0O"))
            {
                Some(value) => !value.is_empty() && value.bytes().all(|byte| (b'0'..=b'7').contains(&byte)),
                None => digits.bytes().all(|byte| byte.is_ascii_digit()),
            },
        },
    }
}

fn decimal(text: &str) -> Option<u64> {
    if !text.bytes().all(|byte| byte.is_ascii_digit() || byte == b'_') {
        return None;
    }
    text.replace('_', "").parse().ok()
}
