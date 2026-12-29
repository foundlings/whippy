use ra_ap_syntax::{Edition, NodeOrToken, Parse, SourceFile, SyntaxKind, SyntaxTreeBuilder, WalkEvent};
use std::collections::BTreeSet;

pub(super) fn recover(
    text: &str,
    edition: Edition,
    original: &Parse<SourceFile>,
) -> Option<Parse<SourceFile>> {
    let mut captures = BTreeSet::new();
    let mut previous = None;
    let mut before_previous = None;
    for token in original
        .syntax_node()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
    {
        if token.kind().is_trivia() {
            continue;
        }
        if token.kind() == SyntaxKind::PIPE
            && let (Some(SyntaxKind::ASYNC_KW), Some((SyntaxKind::USE_KW, start))) =
                (before_previous, previous)
            && !token
                .parent_ancestors()
                .any(|node| node.kind() == SyntaxKind::TOKEN_TREE)
        {
            captures.insert(start);
        }
        before_previous = previous.map(|(kind, _)| kind);
        previous = Some((token.kind(), usize::from(token.text_range().start())));
    }
    if captures.is_empty() {
        return None;
    }
    // Use equal-width trivia only for the parser's second attempt. The returned
    // tree must still expose the original keyword, text and byte ranges.
    let mut shadow = text.to_owned();
    for &start in &captures {
        if shadow.get(start..start + 3)? != "use" {
            return None;
        }
        shadow.replace_range(start..start + 3, "   ");
    }
    let parsed = SourceFile::parse(&shadow, edition);
    if !parsed.errors().is_empty() {
        return None;
    }

    let mut restored = 0;
    let mut builder = SyntaxTreeBuilder::default();
    for event in parsed.syntax_node().preorder_with_tokens() {
        match event {
            WalkEvent::Enter(NodeOrToken::Node(node)) => builder.start_node(node.kind()),
            WalkEvent::Leave(NodeOrToken::Node(_)) => builder.finish_node(),
            WalkEvent::Enter(NodeOrToken::Token(token)) => {
                let start = usize::from(token.text_range().start());
                let end = usize::from(token.text_range().end());
                let mut offsets = captures.range(start..end);
                if let Some(&capture) = offsets.next() {
                    if token.kind() != SyntaxKind::WHITESPACE
                        || token.parent()?.kind() != SyntaxKind::CLOSURE_EXPR
                        || offsets.next().is_some()
                    {
                        return None;
                    }
                    if start < capture {
                        builder.token(SyntaxKind::WHITESPACE, text.get(start..capture)?);
                    }
                    builder.token(SyntaxKind::USE_KW, text.get(capture..capture + 3)?);
                    if capture + 3 < end {
                        builder.token(SyntaxKind::WHITESPACE, text.get(capture + 3..end)?);
                    }
                    restored += 1;
                } else {
                    builder.token(token.kind(), token.text());
                }
            },
            WalkEvent::Leave(NodeOrToken::Token(_)) => {},
        }
    }
    if restored != captures.len() {
        return None;
    }
    builder.finish().cast()
}
