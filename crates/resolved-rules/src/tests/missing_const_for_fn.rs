use super::*;
use ra_ap_syntax::{Edition, SourceFile, TextRange};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn suggests_const_for_simple_free_functions_at_the_correct_insertion_point() {
    let found = sites("fn value() -> i32 { 3 }\npub fn local() -> u8 { let x = 4; x }\nunsafe fn raw() -> u32 { 8 }\nfn identity<T>(v: T) -> T { v }");
    assert_eq!(found.len(), 4);
    assert_eq!(
        found.iter().map(|site| site.insertion).collect::<Vec<_>>(),
        vec![
            TextRange::empty(0.into()),
            TextRange::empty(27.into()),
            TextRange::empty(69.into()),
            TextRange::empty(91.into()),
        ]
    );
}

#[test]
fn rejects_ineligible_functions_and_old_msrv() {
    let found = sites(
        "#[clippy::msrv = \"1.45\"]\nfn old() -> i32 { 1 }\n#[clippy::msrv = \"1.46\"]\nfn current() -> i32 { 2 }\nconst fn already() -> i32 { 3 }\nfn dynamic() -> usize { std::env::args().len() }\nfn with_const<const N: usize>() -> usize { N }\ntrait Value { fn trait_body() -> i32 { 4 } }\n#[test] fn test_body() -> i32 { 5 }\n#[cfg(test)] mod tests { fn hidden() -> i32 { 6 } }\n",
    );
    assert_eq!(found.len(), 1);
    assert_eq!(
        found.first().map(|site| site.insertion),
        Some(TextRange::empty(72.into()))
    );
}

#[test]
fn rejects_macros_and_unsupported_generic_bounds() {
    let found = sites(
        "macro_rules! make { () => { fn generated() -> i32 { 1 } } }\nmake!();\nfn bounded<T: Copy>(value: T) -> T { value }\nfn opaque<T: SomeTrait>(value: T) -> T { value }\n",
    );
    assert!(found.is_empty());
}
