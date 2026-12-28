use crate::extraction::ungroup;
use crate::iterator_map_site::Method;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_filter_map",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

pub fn check(node: &ra_ap_syntax::SyntaxNode) -> Option<Candidate> {
    let map = ast::MethodCallExpr::cast(node.clone())?;
    let map_method = Method::named(&map, "map")?;
    let filter = ast::MethodCallExpr::cast(map.receiver()?.syntax().clone())?;
    let filter_method = Method::named(&filter, "filter")?;
    let filter_closure = ast::ClosureExpr::cast(filter_method.argument()?.syntax().clone())?;
    let map_closure = ast::ClosureExpr::cast(map_method.argument()?.syntax().clone())?;
    let filter_pattern = filter_closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let map_pattern = map_closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let ast::Expr::MethodCallExpr(filter_test) = ungroup(filter_closure.body()?)? else {
        return None;
    };
    if !["is_some", "is_ok"].iter().any(|name| {
        filter_test
            .name_ref()
            .is_some_and(|method| method.text() == *name)
    }) {
        return None;
    }
    let ast::Expr::MethodCallExpr(map_result) = ungroup(map_closure.body()?)? else {
        return None;
    };
    if !["unwrap", "expect", "unwrap_or"].iter().any(|name| {
        map_result
            .name_ref()
            .is_some_and(|method| method.text() == *name)
    }) {
        return None;
    }
    let filter_value = filter_test.receiver()?.syntax().text().to_string();
    let map_value = map_result.receiver()?.syntax().text().to_string();
    let filter_name = filter_pattern
        .strip_prefix('&')
        .unwrap_or(&filter_pattern)
        .trim();
    let map_name = map_pattern.strip_prefix('&').unwrap_or(&map_pattern).trim();
    if !filter_pattern.starts_with('&') && !filter_value.contains(&format!("*{filter_name}")) {
        return None;
    }
    let filter_argument = if filter_pattern.starts_with('&') {
        filter_name.to_string()
    } else {
        format!("*{filter_name}")
    };
    let filter_key = normalize_binding(&filter_value, filter_name, &filter_argument);
    let map_argument = if map_pattern.starts_with('&') {
        map_name.to_string()
    } else {
        format!("*{map_name}")
    };
    let map_key = normalize_binding(&map_value, map_name, &map_argument);
    (filter_key == map_key).then_some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            filter_method.range().start(),
            map.syntax().text_range().end(),
        ),
        message: "this `.filter().map()` can be written more simply with `.filter_map()`",
    })
}

fn normalize_binding(source: &str, name: &str, required: &str) -> String {
    let requires_deref = required.starts_with('*');
    let chars: Vec<char> = source.chars().collect();
    let mut normalized = String::with_capacity(source.len());
    let mut cursor = 0;
    while cursor < chars.len() {
        let star_start = cursor;
        while cursor < chars.len() && chars[cursor] == '*' {
            cursor += 1;
        }
        let stars = cursor - star_start;
        let token_start = cursor;
        if cursor < chars.len() && (chars[cursor].is_ascii_alphabetic() || chars[cursor] == '_') {
            cursor += 1;
            while cursor < chars.len()
                && (chars[cursor].is_ascii_alphanumeric() || chars[cursor] == '_')
            {
                cursor += 1;
            }
            let token: String = chars[token_start..cursor].iter().collect();
            if token == name && (requires_deref == (stars > 0)) {
                normalized.push('$');
            } else {
                normalized.extend(chars[star_start..cursor].iter());
            }
        } else {
            normalized.extend(chars[star_start..cursor].iter());
            if cursor == star_start {
                normalized.push(chars[cursor]);
                cursor += 1;
            }
        }
    }
    normalized
}

#[cfg(test)]
#[path = "tests/manual_filter_map.rs"]
mod tests;
