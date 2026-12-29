use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_unmutated_names_and_quiets_written_mutation() {
    let parsed = SourceFile::parse(
        "const ALWAYS: bool = true; fn f(flag: bool) { while flag { break; } while ALWAYS { break; } let mut live = true; while live { live = false; } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}
