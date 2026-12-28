use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn has_site(body: &str) -> bool {
    let source = format!("fn check(mut x: String) {{ {body} }}");
    SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .any(|node| super::lower(&node).is_some())
}

#[test]
fn recognizes_positive_and_rejects_nearby_negative() {
    assert!(has_site(r###"if x { x = false; true } else { false }"###));
    assert!(has_site(r###"if x { true } else { x = false; false }"###));
    assert!(has_site(r###"if x { x = false; false } else { true }"###));
    assert!(!has_site(r###"if x { x = false; true } else { true }"###));
}
