use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxNode,
    ast::{self, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::crate_in_macro_def",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let item = ast::MacroRules::cast(node.clone())?;
    if !item.attrs().any(|attribute| is_macro_export(&attribute)) {
        return None;
    }
    let tree = item.token_tree()?;
    let tokens = tree
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .collect::<Vec<_>>();
    for (index, token) in tokens.iter().enumerate() {
        let nearby = tokens.get(index..);
        let previous_is_dollar = index
            .checked_sub(1)
            .and_then(|previous| tokens.get(previous))
            .is_some_and(|before| before.text() == "$");
        let followed_by_path_separator =
            nearby
                .and_then(|remaining| remaining.get(1))
                .is_some_and(|after| {
                    after.text() == "::"
                        || after.text() == ":"
                            && nearby
                                .and_then(|remaining| remaining.get(2))
                                .is_some_and(|next| next.text() == ":")
                });
        if token.text() == "crate" && !previous_is_dollar && followed_by_path_separator {
            return Some(Candidate {
                lint: &LINT,
                range: token.text_range(),
                message: "crate refers to the macro call's crate",
            });
        }
    }
    None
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

#[path = "tests/crate_in_macro_def.rs"]
#[cfg(test)]
mod tests;
