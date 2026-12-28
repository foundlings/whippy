use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn has_site(body: &str) -> bool {
    let source = format!("fn check(mut x: bool) {{ {body} }}");
    SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::lower(&node).is_some())
}

#[test]
fn recognizes_positive_and_rejects_nearby_negative() {
    assert!(has_site(r###"if x { x = false; true } else { false }"###));
    // In the else branch the condition is already false. Clearing it has no effect.
    assert!(!has_site(r###"if x { true } else { x = false; false }"###));
    assert!(!has_site(r###"if x { false } else { x = false; true }"###));
    assert!(has_site(r###"if x { x = false; false } else { true }"###));
    assert!(!has_site(r###"if x { x = false; true } else { true }"###));
}

#[test]
fn requires_the_take_minimum_msrv() {
    let source = r###"#[clippy::msrv = "1.39"] fn check(mut value: bool) { let _ = if value { value = false; true } else { false }; }"###;
    assert!(
        !SourceFile::parse(source, Edition::CURRENT)
            .tree()
            .syntax()
            .descendants()
            .any(|node| super::lower(&node).is_some())
    );
}
