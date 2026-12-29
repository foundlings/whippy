use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::macro_metavars_in_unsafe",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode, root: &SyntaxNode) -> Vec<Candidate> {
    let Some(definition) = ast::MacroRules::cast(node.clone()) else {
        return Vec::new();
    };
    let attrs = definition.attrs().collect::<Vec<_>>();
    if !attrs.iter().any(is_macro_export)
        || attrs.iter().any(|attr| {
            attr.simple_name().as_deref() == Some("doc")
                && attr
                    .syntax()
                    .text()
                    .to_string()
                    .chars()
                    .filter(|ch| !ch.is_whitespace())
                    .collect::<String>()
                    == "#[doc(hidden)]"
        })
    {
        return Vec::new();
    }
    let Some(name) = definition.name().map(|name| name.text().to_string()) else {
        return Vec::new();
    };
    let owner = definition.syntax().text_range();
    let invoked = root
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .any(|call| {
            call.path()
                .and_then(|path| path.segment())
                .and_then(|segment| segment.name_ref())
                .is_some_and(|reference| reference.text() == name)
                && {
                    let range = call.syntax().text_range();
                    range.start() < owner.start() || range.end() > owner.end()
                }
        });
    if !invoked {
        return Vec::new();
    }
    let Some(tree) = definition.token_tree() else {
        return Vec::new();
    };
    let mut arm_count = 0_u8;
    let mut capture_next = false;
    let mut skip_arrow_tail = false;
    let mut transcriber = None;
    let mut elements = tree
        .syntax()
        .children_with_tokens()
        .filter(|element| {
            !element
                .as_token()
                .is_some_and(|token| token.kind().is_trivia())
        })
        .peekable();
    while let Some(element) = elements.next() {
        if skip_arrow_tail {
            skip_arrow_tail = false;
            continue;
        }
        let direct_arrow = element.as_token().is_some_and(|token| token.text() == "=>");
        let split_arrow = element.as_token().is_some_and(|token| token.text() == "=")
            && elements
                .peek()
                .is_some_and(|next| next.as_token().is_some_and(|token| token.text() == ">"));
        if direct_arrow || split_arrow {
            arm_count = arm_count.saturating_add(1);
            capture_next = true;
            if split_arrow {
                skip_arrow_tail = true;
            }
            continue;
        }
        if capture_next {
            transcriber = element.into_node().and_then(ast::TokenTree::cast);
            capture_next = false;
        }
    }
    if arm_count != 1 {
        return Vec::new();
    }
    let Some(transcriber) = transcriber else {
        return Vec::new();
    };
    let tokens = transcriber
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .collect::<Vec<_>>();
    let variables = (0..tokens.len())
        .filter_map(|index| metavariable(&tokens, index).map(|name| (index, name.to_owned())))
        .collect::<Vec<_>>();
    let blocks = unsafe_blocks(&tokens);
    let mut candidates = Vec::new();
    for &(start, end) in &blocks {
        let has_unshared_variable = variables
            .iter()
            .filter(|variable| start <= variable.0 && variable.0 <= end)
            .any(|variable| {
                let name = &variable.1;
                !variables.iter().any(|other| {
                    other.1.as_str() == name.as_str()
                        && !blocks.iter().any(|(unsafe_start, unsafe_end)| {
                            *unsafe_start <= other.0 && other.0 <= *unsafe_end
                        })
                })
            });
        if has_unshared_variable
            && let (Some(first), Some(last)) = (tokens.get(start), tokens.get(end))
        {
            candidates.push(Candidate {
                lint: &LINT,
                range: TextRange::new(first.text_range().start(), last.text_range().end()),
                message: "macro metavariable expands inside an unsafe block",
            });
        }
    }
    candidates
}

fn is_macro_export(attr: &ast::Attr) -> bool {
    attr.simple_name().as_deref() == Some("macro_export")
        || attr
            .syntax()
            .text()
            .to_string()
            .chars()
            .filter(|character| !character.is_whitespace())
            .collect::<String>()
            == "#[macro_export]"
}

fn metavariable(tokens: &[ra_ap_syntax::SyntaxToken], index: usize) -> Option<&str> {
    if tokens.get(index)?.text() != "$" {
        return None;
    }
    let name = tokens.iter().skip(index).nth(1)?.text();
    (name != "crate"
        && name
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_alphabetic() || character == '_'))
    .then_some(name)
}

fn unsafe_blocks(tokens: &[ra_ap_syntax::SyntaxToken]) -> Vec<(usize, usize)> {
    let mut blocks = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if token.text() != "unsafe"
            || tokens
                .iter()
                .skip(index)
                .nth(1)
                .is_none_or(|next| next.text() != "{")
        {
            continue;
        }
        let mut depth = 0_u32;
        for (end, current) in tokens.iter().enumerate().skip(index).skip(1) {
            match current.text() {
                "{" => depth = depth.saturating_add(1),
                "}" => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        blocks.push((index, end));
                        break;
                    }
                },
                _ => {},
            }
        }
    }
    blocks
}

#[path = "tests/macro_metavars_in_unsafe.rs"]
#[cfg(test)]
mod tests;
