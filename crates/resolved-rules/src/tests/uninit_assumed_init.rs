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
    assert!(has_site(
        r###"MaybeUninit::<String>::uninit().assume_init()"###
    ));
    assert!(!has_site(
        r###"MaybeUninit::<u8>::uninit().assume_init()"###
    ));
}
