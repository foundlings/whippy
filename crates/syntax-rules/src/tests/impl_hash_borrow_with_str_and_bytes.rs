use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn requires_hash_and_both_written_borrow_implementations() {
    let tree = SourceFile::parse("struct S; impl std::hash::Hash for S {} impl std::borrow::Borrow<str> for S { fn borrow(&self) -> &str { \"\" } } impl std::borrow::Borrow<[u8]> for S { fn borrow(&self) -> &[u8] { &[] } }", Edition::CURRENT).tree();
    assert_eq!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .count(),
        1
    );
}

fn imported_count(import: &str, extra: &str) -> usize {
    let source = format!(
        "{import} struct Label; impl Hash for Label {{}}
        impl std::borrow::Borrow<str> for Label {{}} {extra}"
    );
    SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count()
}

#[test]
fn grouped_hash_requires_a_local_binding_and_both_views() {
    let bytes = "impl std::borrow::Borrow<[u8]> for Label {}";
    let group = "use std::hash::{Hasher, Hash};";
    assert_eq!(imported_count(group, bytes), 1);
    assert_eq!(imported_count("use core::hash::Hash;", bytes), 1);
    assert_eq!(imported_count(group, ""), 0);
    assert_eq!(
        imported_count(
            group,
            "mod other { struct Label; impl std::borrow::Borrow<[u8]> for Label {} }"
        ),
        0
    );
    for unrelated in [
        "mod other { use std::hash::{Hasher,Hash}; } trait Hash {}",
        "use std::hash::Hash as Other; trait Hash {}",
        "use custom::hash::{Hasher,Hash};",
        "mod std {} use std::hash::{Hasher,Hash};",
    ] {
        assert_eq!(imported_count(unrelated, bytes), 0, "{unrelated}");
    }
}
