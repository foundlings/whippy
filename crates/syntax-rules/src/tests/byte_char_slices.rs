use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn locates_the_inner_shared_borrow_and_excludes_mixed_or_repeated_arrays() {
    let tree = SourceFile::parse(
        r#"fn f() { let _ = (&&[(b'Z')], &mut [b'\n'], &[b'Z', 1], [b'Z'; 1], [b'Z', /* note */ b'T'], [#[cfg(any())] 0, b'Z']); }"#,
        Edition::Edition2024,
    )
    .tree();
    let spellings = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(spellings, ["&[(b'Z')]", r"[b'\n']"]);
}
