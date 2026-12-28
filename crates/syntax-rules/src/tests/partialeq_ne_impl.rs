use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn accepts_explicit_standard_path_and_avoids_a_shadowed_prelude_name() {
    let parsed = SourceFile::parse(
        "struct Object;
         trait PartialEq { fn ne(&self) -> bool; }
         impl PartialEq for Object { fn ne(&self) -> bool { true } }
         impl std::cmp::PartialEq for Object {
            fn eq(&self, _: &Self) -> bool { true }
            #[inline]
            fn ne(&self, _: &Self) -> bool { false }
         }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let found: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(found, ["fn ne(&self, _: &Self) -> bool { false }"]);
}
