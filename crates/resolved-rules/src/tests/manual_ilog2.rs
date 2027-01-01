#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

fn facts(site: &Site, type_name: &str) -> Facts {
    let ask = site.question();
    [Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Type(Type::Integer(type_name.to_owned())),
    }]
    .into_iter()
    .collect()
}

#[test]
fn recognizes_literal_ilog_and_matching_unsigned_leading_zero_forms() {
    let source = r#"
        macro_rules! access { ($value:expr) => { $value } }
        fn f(byte: u8, short: u16, word: u32, large: u64, signed: i32) {
            let _ = 7 - byte.leading_zeros();
            let _ = 15 - short.leading_zeros();
            let _ = 31 - word.leading_zeros();
            let _ = 63 - large.leading_zeros();
            let _ = access!(word).ilog(2);
            let _ = signed.ilog(2);
        }
    "#;
    let found = sites(source);
    assert_eq!(found.len(), 6);
    let expected = ["u8", "u16", "u32", "u64", "u32", "i32"];
    let replacement = [
        "byte.ilog2()",
        "short.ilog2()",
        "word.ilog2()",
        "large.ilog2()",
        "access!(word).ilog2()",
        "signed.ilog2()",
    ];
    for (site, (type_name, replacement)) in found.iter().zip(expected.into_iter().zip(replacement))
    {
        let evidence = facts(site, type_name);
        assert!(site.check(&evidence).is_some());
        assert_eq!(site.edit().replacement, replacement);
    }
}

#[test]
fn rejects_wrong_width_signed_custom_and_nonliteral_shapes() {
    let source = r#"
        struct Custom;
        impl Custom { fn leading_zeros(self) -> u32 { 0 } }
        fn f(value: u32, signed: i32, custom: Custom) {
            let _ = 63 - value.leading_zeros();
            let _ = 31 - signed.leading_zeros();
            let _ = 31 - custom.leading_zeros();
            let _ = value.ilog(3);
            const TWO: u32 = 2;
            let _ = value.ilog(TWO);
            macro_rules! two { () => { 2 } }
            let _ = value.ilog(two!());
        }
    "#;
    let found = sites(source);
    assert_eq!(found.len(), 3);
    for (site, type_name) in found.iter().zip(["u32", "i32", "Other"]) {
        assert!(site.check(&facts(site, type_name)).is_none());
    }
}

#[test]
fn gates_only_subtraction_by_its_written_msrv() {
    let source = r#"
        #[clippy::msrv = "1.66"]
        fn old(value: u32) {
            let _ = 31 - value.leading_zeros();
            let _ = value.ilog(2);
        }
        #[clippy::msrv = "1.67"]
        fn current(value: u32) { let _ = 31 - value.leading_zeros(); }
    "#;
    let found = sites(source);
    assert_eq!(found.len(), 3);
    assert!(!found[0].supports_msrv(None, None));
    assert!(found[1].supports_msrv(None, None));
    assert!(found[2].supports_msrv(None, None));
}
