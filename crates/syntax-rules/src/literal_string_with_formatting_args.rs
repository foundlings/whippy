//! Written string literals containing format arguments outside format macros.
use ra_ap_syntax::{
    AstNode, AstToken, Edition, SyntaxNode, TextRange, ast,
    ast::{HasName, IsString},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::literal_string_with_formatting_args",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

struct Decoded {
    text: String,
    original: Vec<TextRange>,
}

impl Decoded {
    fn new(token: &ast::String) -> Option<Self> {
        let mut text = String::new();
        let mut original = Vec::new();
        let start = token.syntax().text_range().start();
        let mut valid = true;
        token.escaped_char_ranges(&mut |range, character| {
            if let (Some(range), Ok(character)) = (range.checked_add(start), character) {
                text.push(character);
                original.extend(std::iter::repeat_n(range, character.len_utf8()));
            } else {
                valid = false;
            }
        });
        valid.then_some(Self { text, original })
    }

    fn range(&self, start: usize, length: usize) -> Option<TextRange> {
        let first = self.original.get(start)?;
        let last = self
            .original
            .get(start.checked_add(length)?.checked_sub(1)?)?;
        Some(first.cover(*last))
    }
}

/// Finds Clippy's written placeholders whose names occur in the enclosing function's MIR locals.
#[must_use]
pub struct Site {
    pub candidate: Candidate,
    pub primary_spans: Vec<TextRange>,
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Site> {
    let token = if let Some(call) = ast::MacroCall::cast(node.clone()) {
        let path = call.path()?;
        if !matches!(
            &*path.as_single_name_ref()?.text(),
            "assert" | "debug_assert"
        ) {
            return None;
        }
        // Only inspect a written leading expression. Message arguments are format strings.
        let tree = call.token_tree()?;
        let first = tree
            .syntax()
            .children_with_tokens()
            .skip(1)
            .find(|part| !part.kind().is_trivia())?
            .into_token()?;
        ast::String::cast(first)?
    } else {
        let literal = ast::Literal::cast(node.clone())?;
        let ast::LiteralKind::String(token) = literal.kind() else {
            return None;
        };
        token
    };
    if !token.text().contains('{') {
        return None;
    }
    let Some(decoded) = Decoded::new(&token) else {
        return None;
    };
    if !decoded.text.contains('{') {
        return None;
    }
    let mut primary_spans = Vec::new();
    let mut local_names = None;
    let mut cursor = 0;
    while let Some(relative) = decoded
        .text
        .get(cursor..)
        .and_then(|text| text.find(['{', '}']))
    {
        let Some(start) = cursor.checked_add(relative) else {
            break;
        };
        let Some(tail) = decoded.text.get(start..) else {
            break;
        };
        if let Some(rest) = tail.strip_prefix("{{").or_else(|| tail.strip_prefix("}}")) {
            let consumed = tail.len().saturating_sub(rest.len());
            let Some(next) = start.checked_add(consumed) else {
                break;
            };
            cursor = next;
            continue;
        }
        let Some(after_open) = tail.strip_prefix('{') else {
            cursor = start.saturating_add(1);
            continue;
        };
        let Some(relative_end) = after_open.find('}') else {
            break;
        };
        let Some(end) = start
            .checked_add(relative_end)
            .and_then(|value| value.checked_add(2))
        else {
            break;
        };
        let Some(body) = decoded
            .text
            .get(start.saturating_add(1)..end.saturating_sub(1))
        else {
            break;
        };
        let colon = body.find(':');
        let (name, has_specifier) = if let Some(colon) = colon {
            // Preserve Clippy's current relative-offset behavior for specifier fields.
            let ident_start = start.saturating_add(1);
            let ident_end = colon;
            if body.get(colon + 1..)?.starts_with("..") {
                cursor = end;
                continue;
            }
            let name = decoded.text.get(ident_start..ident_end);
            (name.filter(|name| is_identifier(name)), true)
        } else {
            let name = body.trim_end();
            (is_identifier(name).then_some(name), false)
        };
        let captured_local = if let Some(name) = name {
            let names = local_names.get_or_insert_with(|| {
                let Some(body) = node.ancestors().find(|parent| body_scope(parent)) else {
                    return Vec::new();
                };
                body.descendants()
                    .filter(|child| {
                        ast::IdentPat::can_cast(child.kind())
                            && child.ancestors().find(|ancestor| body_scope(ancestor))
                                == Some(body.clone())
                    })
                    .filter_map(|child| ast::IdentPat::cast(child)?.name())
                    .map(|name| name.to_string())
                    .collect()
            });
            names.iter().any(|local| local == name)
        } else {
            has_specifier
        };
        if captured_local && !(body.trim().is_empty() && !has_specifier) {
            if let Some(range) = decoded.range(start, end.saturating_sub(start)) {
                primary_spans.push(range);
            }
        }
        cursor = end;
    }
    let range = *primary_spans.first()?;
    let message = if primary_spans.len() == 1 {
        "this looks like a formatting argument but it is not part of a formatting macro"
    } else {
        "these look like formatting arguments but are not part of a formatting macro"
    };
    Some(Site {
        candidate: Candidate {
            lint: &LINT,
            range,
            message,
        },
        primary_spans,
    })
}

fn body_scope(node: &SyntaxNode) -> bool {
    ast::Fn::can_cast(node.kind()) || ast::ClosureExpr::can_cast(node.kind())
}

fn is_identifier(text: &str) -> bool {
    let parsed = ast::Expr::parse(text, Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return false;
    }
    let ast::Expr::PathExpr(path) = parsed.tree() else {
        return false;
    };
    path.path()
        .is_some_and(|path| path.as_single_name_ref().is_some())
}

#[cfg(test)]
#[path = "tests/literal_string_with_formatting_args.rs"]
mod tests;
