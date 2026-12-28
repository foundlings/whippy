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
        r###"let mut x: Vec<u8> = Vec::with_capacity(2); unsafe { x.set_len(2); }"###
    ));
    assert!(!has_site(
        r###"let mut x: Vec<MaybeUninit<u8>> = Vec::with_capacity(2); unsafe { x.set_len(2); }"###
    ));
}
