use ra_ap_syntax::{NodeOrToken, SyntaxToken, ast};

type Argument = Vec<NodeOrToken<ast::TokenTree, SyntaxToken>>;

/// Keep nested groups intact so a word inside a group cannot qualify the outer attribute.
pub(crate) fn split(tree: &ast::TokenTree) -> impl Iterator<Item = Argument> {
    let mut elements = ast::TokenTreeChildren::new(tree).peekable();
    std::iter::from_fn(move || {
        elements.peek()?;
        Some(
            elements
                .by_ref()
                .take_while(|element| element.as_token().is_none_or(|token| token.text() != ","))
                .collect(),
        )
    })
}
