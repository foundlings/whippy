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
    assert!(has_site(r###"mem::replace(&mut x, Some(1))"###));
    assert!(!has_site(r###"x.replace(1)"###));
}

#[test]
fn requires_the_option_replace_minimum_msrv() {
    let source = r###"#[clippy::msrv = "1.30"] fn check() { let mut value = Some(1); let _ = mem::replace(&mut value, Some(2)); }"###;
    assert!(
        !SourceFile::parse(source, Edition::CURRENT)
            .tree()
            .syntax()
            .descendants()
            .any(|node| super::lower(&node).is_some())
    );
}
