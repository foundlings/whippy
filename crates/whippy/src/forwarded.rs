//! Source edits for arguments passed intact to a local declarative macro.
use ra_ap_syntax::{AstNode, SyntaxKind, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Span, Want};
use whippy_resolved_rules::SourceEdit;

pub(crate) struct Input {
    pub candidate: Candidate,
    pub edit: SourceEdit,
    pub ask: Ask,
}

pub(crate) fn collect(call: &ast::MacroCall, output: &mut Vec<Input>) {
    let Some(tree) = call.token_tree() else {
        return;
    };
    if !tree
        .syntax()
        .children()
        .any(|node| ast::TokenTree::can_cast(node.kind()))
    {
        return;
    }
    let tokens: Vec<_> = tree
        .syntax()
        .children_with_tokens()
        .filter(|token| !token.kind().is_trivia())
        .collect();
    let [_, arguments @ .., _] = tokens.as_slice() else {
        return;
    };
    for argument in arguments.split(|token| token.kind() == SyntaxKind::COMMA) {
        let [name, bang, body] = argument else {
            continue;
        };
        if bang.kind() != SyntaxKind::BANG {
            continue;
        }
        let Some(name) = name.as_token() else {
            continue;
        };
        let Some(body) = body.as_node().cloned().and_then(ast::TokenTree::cast) else {
            continue;
        };
        let (want, lint, message, replacement) = match name.text() {
            "format" => (
                Want::ForwardFormat,
                &whippy_invocation_rules::useless_format::LINT,
                "useless use of `format!`",
                whippy_invocation_rules::forward_format::replacement(&body),
            ),
            "vec" => (
                Want::ForwardVec,
                &whippy_resolved_rules::useless_vec::LINT,
                "useless use of `vec!`",
                whippy_resolved_rules::forward_vec::replacement(&body),
            ),
            _ => continue,
        };
        let Some(replacement) = replacement else {
            continue;
        };
        let range = TextRange::new(name.text_range().start(), body.syntax().text_range().end());
        if tree.syntax().children_with_tokens().any(|part| {
            part.kind() == SyntaxKind::COMMENT && range.contains_range(part.text_range())
        }) {
            continue;
        }
        output.push(Input {
            candidate: Candidate {
                lint,
                range,
                message,
            },
            edit: SourceEdit { range, replacement },
            ask: Ask {
                span: Span {
                    start: range.start().into(),
                    end: range.end().into(),
                },
                want,
            },
        });
    }
}
