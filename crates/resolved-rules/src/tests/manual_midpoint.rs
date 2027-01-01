#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::BinExpr::cast)
        .filter_map(|binary| Site::lower(&binary))
        .collect()
}

fn facts(site: &Site, type_name: &str, floating: bool) -> Facts {
    let ty = if type_name == "Other" {
        Type::Other
    } else if floating {
        Type::Float(type_name.to_owned())
    } else {
        Type::Integer(type_name.to_owned())
    };
    site.asks()
        .into_iter()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Type(ty.clone()),
        })
        .collect()
}

#[test]
fn matches_all_thirteen_original_forms_and_reverses_served_edits() {
    let source = r#"
        macro_rules! two { () => { 2 } }
        #[clippy::msrv = "1.85"]
        fn main(a: u32, f: f32) {
            let _ = (a + 5) / 2;
            let _ = (a + 5) >> 1;
            let _ = (f + 5.0) / 2.0;
            let _ = (f + 10.0) * 0.5;
            let _ = 0.5 * (f + 10.0);
            let _: u32 = 5 + (8 + 8) / 2 + 2;
            let _: u32 = const { (8 + 8) / 2 };
            let _: f64 = const { (8.0f64 + 8.) / 2. };
            let _: u32 = (u32::default() + u32::default()) / 2;
            let _: u32 = (two!() + two!()) / 2;
            let _ = (f + 1.0) / 2.0;
            let _ = (1.0 + f) / 2.0;
        }
        #[clippy::msrv = "1.87"]
        fn signed(i: i32) { let _ = (i + 10) / 2; }
    "#;
    let found = sites(source);
    assert_eq!(found.len(), 13);
    let expected = [
        ("u32", false, "u32::midpoint(a, 5)"),
        ("u32", false, "u32::midpoint(a, 5)"),
        ("f32", true, "f32::midpoint(f, 5.0)"),
        ("f32", true, "f32::midpoint(f, 10.0)"),
        ("f32", true, "f32::midpoint(f, 10.0)"),
        ("u32", false, "u32::midpoint(8, 8)"),
        ("u32", false, "u32::midpoint(8, 8)"),
        ("f64", true, "f64::midpoint(8.0f64, 8.)"),
        (
            "u32",
            false,
            "u32::midpoint(u32::default(), u32::default())",
        ),
        ("u32", false, "u32::midpoint(two!(), two!())"),
        ("f32", true, "f32::midpoint(f, 1.0)"),
        ("f32", true, "f32::midpoint(1.0, f)"),
        ("i32", false, "i32::midpoint(i, 10)"),
    ];
    let mut edits = Vec::new();
    for (site, (type_name, floating, replacement)) in found.iter().zip(expected) {
        let evidence = facts(site, type_name, floating);
        assert_eq!(
            site.check(&evidence, None, None)
                .map(|candidate| candidate.range),
            Some(site.range)
        );
        let edit = site.edit(&evidence).expect("resolved midpoint edit");
        assert_eq!(edit.replacement, replacement);
        edits.push(edit);
    }
    let mut served = source.to_owned();
    edits.sort_by_key(|edit| std::cmp::Reverse(u32::from(edit.range.start())));
    for edit in edits {
        served.replace_range(
            usize::from(edit.range.start())..usize::from(edit.range.end()),
            &edit.replacement,
        );
    }
    assert!(sites(&served).is_empty());
}

#[test]
fn excludes_unsupported_shapes_and_honors_signed_msrv() {
    let source = r#"
        macro_rules! add { ($a:expr, $b:expr) => { $a + $b } }
        macro_rules! divisor { () => { 2 } }
        #[derive(Copy, Clone)] struct Custom;
        impl std::ops::Add for Custom {
            type Output = Self;
            fn add(self, _: Self) -> Self { self }
        }
        impl std::ops::Div<u32> for Custom {
            type Output = Self;
            fn div(self, _: u32) -> Self { self }
        }
        fn f(a: u32, i: i32, f: f32, custom: Custom) {
            let _ = (a + 5 + 7) / 2;
            let _ = add!(a, 5) / 2;
            let _ = (a + 5) / divisor!();
            let _ = (a + 5) / 4;
            let _ = (a + 5) / 2.0;
            let _ = (a + 5) >> 1;
            let _ = (i + 1) / 2;
            let _ = (i + 10) / 2;
            let _ = (f + 10.0) / (1.0 + 1.0);
            let _ = (custom + custom) / 2;
        }
    "#;
    let found = sites(source);
    assert_eq!(found.len(), 5);
    let expected_types = [
        ("u32", false),
        ("u32", false),
        ("i32", false),
        ("i32", false),
        ("Other", false),
    ];
    let expected_results = [false, true, false, true, false];
    for (position, ((site, (type_name, floating)), expected)) in found
        .iter()
        .zip(expected_types)
        .zip(expected_results)
        .enumerate()
    {
        let evidence = if position == 0 {
            site.asks()
                .into_iter()
                .enumerate()
                .map(|(index, ask)| Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer: if index == 2 {
                        Answer::Type(Type::Float("f64".to_owned()))
                    } else if floating {
                        Answer::Type(Type::Float(type_name.to_owned()))
                    } else {
                        Answer::Type(Type::Integer(type_name.to_owned()))
                    },
                })
                .collect()
        } else {
            facts(site, type_name, floating)
        };
        assert_eq!(site.check(&evidence, None, None).is_some(), expected);
    }
}

#[test]
fn keeps_the_two_signed_msrv_boundaries_distinct() {
    let old = "#[clippy::msrv = \"1.86\"] fn f(i: i32) { let _ = (i + 10) / 2; }";
    let new = "#[clippy::msrv = \"1.87\"] fn f(i: i32) { let _ = (i + 10) / 2; }";
    let old_site = sites(old).into_iter().next().expect("signed expression");
    let new_site = sites(new).into_iter().next().expect("signed expression");
    let evidence = facts(&old_site, "i32", false);
    assert!(old_site.check(&evidence, None, None).is_none());
    let evidence = facts(&new_site, "i32", false);
    assert!(new_site.check(&evidence, None, None).is_some());
}

#[test]
fn applies_configured_manifest_and_local_unsigned_msrv_precedence() {
    let source = "fn f(a: u32) { let _ = (a + 10) / 2; }";
    let site = sites(source)
        .into_iter()
        .next()
        .expect("unsigned expression");
    assert!(!site.supports_msrv(None, Some((1, 84))));
    assert!(site.supports_msrv(None, Some((1, 85))));
    assert!(!site.supports_msrv(Some("1.84"), Some((1, 85))));
    assert!(site.supports_msrv(Some("1.85"), Some((1, 84))));

    let local = "#[clippy::msrv = \"1.84\"] fn f(a: u32) { let _ = (a + 10) / 2; }";
    let local_site = sites(local)
        .into_iter()
        .next()
        .expect("local unsigned expression");
    assert!(!local_site.supports_msrv(Some("1.85"), Some((1, 85))));
}

#[test]
fn preserves_comments_between_written_operands() {
    let source = "fn f(a: u32) { let _ = (a + /* keep this */ 5) / 2; }";
    let site = sites(source)
        .into_iter()
        .next()
        .expect("commented expression");
    let evidence = facts(&site, "u32", false);
    assert_eq!(
        site.edit(&evidence).map(|edit| edit.replacement),
        Some("u32::midpoint(a, /* keep this */ 5)".to_owned())
    );
}

#[test]
fn permits_a_shift_count_type_that_differs_from_the_unsigned_operands() {
    let source = "fn f(value: u16) { let _ = (value + 10) >> 1u32; }";
    let site = sites(source).into_iter().next().expect("shift expression");
    let evidence = facts(&site, "u16", false);
    assert!(site.check(&evidence, None, None).is_some());
    assert_eq!(
        site.edit(&evidence).map(|edit| edit.replacement),
        Some("u16::midpoint(value, 10)".to_owned())
    );
}

#[test]
fn keeps_both_operand_delimiters_and_normalizes_the_comma() {
    for (source, expected) in [
        (
            "fn f(a: u32) { let _ = (a+(5))/2; }",
            "u32::midpoint(a, (5))",
        ),
        (
            "fn f(a: u32) { let _ = ((a)+5)/2; }",
            "u32::midpoint((a), 5)",
        ),
    ] {
        let site = sites(source)
            .into_iter()
            .next()
            .expect("midpoint expression");
        let evidence = facts(&site, "u32", false);
        assert_eq!(
            site.edit(&evidence).map(|edit| edit.replacement),
            Some(expected.to_owned())
        );
    }
}
