use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowered(source: &str) -> bool {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .any(|node| Site::lower(&node).is_some())
}

#[test]
fn requires_a_standard_option_failure_return() {
    assert!(lowered(
        "fn f(x: Option<i32>) -> Option<i32> { let Some(v) = x else { return None; }; Some(v) }"
    ));
    assert!(lowered(
        "fn f(x: Option<i32>) -> Option<i32> { if x.is_none() { return None; } x }"
    ));
    assert!(!lowered(
        "fn f(x: Option<i32>) -> Option<i32> { let Some(v) = x else { panic!(); }; Some(v) }"
    ));
}

#[test]
fn borrowed_payload_edits_preserve_aliases_and_mutability() {
    for (pattern, replacement) in [
        ("ref x", "let x = f.opt.as_ref()?;"),
        ("ref mut x", "let x = f.opt.as_mut()?;"),
        ("ref x @ ref y", "let x @ y = f.opt.as_ref()?;"),
        ("ref x @ W(_)", "let x @ &W(_) = f.opt.as_ref()?;"),
        ("ref mut x @ W(_)", "let x @ &mut W(_) = f.opt.as_mut()?;"),
    ] {
        let source =
            format!("fn test() {{ let Some({pattern}) = f.opt else {{ return None; }}; }}");
        let tree = SourceFile::parse(&source, Edition::Edition2024).tree();
        let edits: Vec<_> = tree
            .syntax()
            .descendants()
            .filter_map(|node| match Site::lower(&node)?.edit()? {
                super::Edit::Review(text) => Some(text.to_owned()),
                super::Edit::Machine(_) => None,
            })
            .collect();
        assert_eq!(edits, [replacement]);
    }
}
