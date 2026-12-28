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
    assert!(has_site(r###"mem::replace(&mut x, String::default())"###));
    assert!(!has_site(r###"mem::replace(&mut x, String::from("x"))"###));
}

#[test]
fn rejects_discarded_results_and_old_msrv() {
    assert!(!has_site(r###"mem::replace(&mut x, String::default());"###));
    let source = r###"#[clippy::msrv = "1.39"] fn check(mut value: String) { let _ = mem::replace(&mut value, String::default()); }"###;
    assert!(
        !SourceFile::parse(source, Edition::CURRENT)
            .tree()
            .syntax()
            .descendants()
            .any(|node| super::lower(&node).is_some())
    );
}
