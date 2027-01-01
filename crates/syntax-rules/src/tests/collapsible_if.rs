use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn found(source: &str, chains: bool) -> usize {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node, chains))
        .count()
}

#[test]
fn let_conditions_join_only_with_let_chains() {
    let nested = "fn f() { if let Some(x) = y { if x { run(); } } }";
    assert_eq!(found(nested, true), 1);
    assert_eq!(found(nested, false), 0);
    assert_eq!(found("fn f() { if a { if b { run(); } } }", false), 1);
    assert_eq!(found("fn f() { if a { if b { run(); } run(); } }", true), 0);
}

#[test]
fn grouping_and_trailing_comments_allow_a_join() {
    for body in ["((if b {}))", "(if b {});", "if b {} // trailing\n"] {
        assert_eq!(found(&format!("fn f() {{ if a {{ {body} }} }}"), false), 1);
    }
}

#[test]
fn leading_comments_attributes_and_blocks_prevent_a_join() {
    for body in [
        "/* leading */ (if b {})",
        "#[allow(unused)] if b {}",
        "{ if b {} }",
        "(if b {} else {})",
    ] {
        assert_eq!(found(&format!("fn f() {{ if a {{ {body} }} }}"), true), 0);
    }
}

#[test]
fn plain_nested_if_has_three_machine_edits() {
    let source =
        "fn f() {\n    if n > 0 {\n        if x.read() != y.read() { return false; }\n    }\n}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let node = parsed
        .tree()
        .syntax()
        .descendants()
        .find(|node| super::check(node, false).is_some());
    assert!(node.is_some());
    let edits = node.and_then(|node| super::machine_edits(&node));
    assert_eq!(edits.as_ref().map(Vec::len), Some(3));
    if let Some(edits) = edits {
        let parts: Vec<_> = edits
            .iter()
            .map(|edit| {
                (
                    source.get(std::ops::Range::<usize>::from(edit.range)),
                    edit.replacement.as_str(),
                )
            })
            .collect();
        assert_eq!(
            parts,
            vec![(Some(" {"), ""), (Some("\n    }"), ""), (Some("if"), "&&")]
        );
    }
}

#[test]
fn unsafe_shapes_have_no_machine_edits() {
    for source in [
        "fn f() { if a { if b {} else {} } }",
        "fn f() { if a { /* keep */ if b {} } }",
        "fn f() { if let Some(x) = y { if x {} } }",
    ] {
        let parsed = SourceFile::parse(source, Edition::Edition2024);
        for node in parsed.tree().syntax().descendants() {
            if super::check(&node, false).is_some() {
                assert!(super::machine_edits(&node).is_none());
            }
        }
    }
}

#[test]
fn disjunctions_are_parenthesized_before_short_circuit_joining() {
    let source = "fn f() {\n    if a || b {\n        if c || d { run(); }\n    }\n}";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let edits = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::check(&node, false).and_then(|_| super::machine_edits(&node)));
    assert_eq!(edits.as_ref().map(Vec::len), Some(7));
    if let Some(edits) = edits {
        let replacements: Vec<_> = edits.iter().map(|edit| edit.replacement.as_str()).collect();
        assert_eq!(replacements, vec!["", "", "&&", "(", ")", "(", ")"]);
    }
}
