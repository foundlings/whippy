use ra_ap_syntax::{
    Edition, NodeOrToken, Parse, SourceFile, SyntaxKind, SyntaxTreeBuilder, TextRange, WalkEvent,
};
use std::collections::BTreeMap;

pub(super) fn recover(
    text: &str,
    edition: Edition,
    original: &Parse<SourceFile>,
) -> Option<Parse<SourceFile>> {
    let mut captures = BTreeMap::new();
    let mut previous: Option<(SyntaxKind, TextRange)> = None;
    let mut before_previous = None;
    for token in original
        .syntax_node()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
    {
        if token.kind().is_trivia() {
            continue;
        }
        if matches!(token.kind(), SyntaxKind::PIPE | SyntaxKind::PIPE2)
            && let (Some(SyntaxKind::ASYNC_KW), Some((SyntaxKind::USE_KW, range))) =
                (before_previous, previous)
            && !token
                .parent_ancestors()
                .any(|node| node.kind() == SyntaxKind::TOKEN_TREE)
        {
            captures.insert(usize::from(range.start()), usize::from(range.end()));
        }
        before_previous = previous.map(|(kind, _)| kind);
        previous = Some((token.kind(), token.text_range()));
    }
    if captures.is_empty() {
        return None;
    }
    // Use equal-width trivia only for the parser's second attempt. The returned
    // tree must still expose the original keyword, text and byte ranges.
    let mut shadow = text.to_owned();
    for (&start, &end) in &captures {
        if shadow.get(start..end)? != "use" {
            return None;
        }
        shadow.replace_range(start..end, "   ");
    }
    let parsed = SourceFile::parse(&shadow, edition);
    if !parsed.errors().is_empty() {
        return None;
    }

    let mut captures = captures.into_iter().peekable();
    let mut builder = SyntaxTreeBuilder::default();
    for event in parsed.syntax_node().preorder_with_tokens() {
        match event {
            WalkEvent::Enter(NodeOrToken::Node(node)) => builder.start_node(node.kind()),
            WalkEvent::Leave(NodeOrToken::Node(_)) => builder.finish_node(),
            WalkEvent::Enter(NodeOrToken::Token(token)) => {
                let start = usize::from(token.text_range().start());
                let end = usize::from(token.text_range().end());
                if captures.peek().is_some_and(|&(offset, _)| offset < end) {
                    let (capture, capture_end) = captures.next()?;
                    if token.kind() != SyntaxKind::WHITESPACE
                        || token.parent()?.kind() != SyntaxKind::CLOSURE_EXPR
                        || capture < start
                        || capture_end > end
                    {
                        return None;
                    }
                    if start < capture {
                        builder.token(SyntaxKind::WHITESPACE, text.get(start..capture)?);
                    }
                    builder.token(SyntaxKind::USE_KW, text.get(capture..capture_end)?);
                    if capture_end < end {
                        builder.token(SyntaxKind::WHITESPACE, text.get(capture_end..end)?);
                    }
                } else {
                    builder.token(token.kind(), token.text());
                }
            },
            WalkEvent::Leave(NodeOrToken::Token(_)) => {},
        }
    }
    if captures.next().is_some() {
        return None;
    }
    builder.finish().cast()
}
