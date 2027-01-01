use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type, Want};

#[test]
fn lowers_decimal_literals_in_supported_macro_spellings() {
    let source = SourceFile::parse(
        "fn f() { let _: Vec<f32> = vec![0.123456789, 0.123456789e2, 2.0f32]; println!(\"{x:?}\", 8.888888888888888); println!(\"{x}\", 1.23456789); custom!(1.23456789); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node, &mut Vec::new()))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(
        sites
            .iter()
            .all(|site| site.ask().want == Want::MacroFloatWidth)
    );
}

#[test]
fn uses_only_confirmed_float_widths_and_returns_a_literal_edit() {
    let source = SourceFile::parse(
        "fn f() { let _: Vec<f32> = vec![0.123_456_789]; }",
        Edition::Edition2024,
    );
    let maybe_site = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| Site::lower(&node, &mut Vec::new()))
        .next();
    let Some(site) = maybe_site else {
        assert!(false, "expected one macro literal site");
        return;
    };
    let supported: Facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Type(Type::Float("f32".to_owned())),
    }]
    .into_iter()
    .collect();
    let checked = site.check(&supported);
    assert!(checked.is_some());
    if let Some((candidate, edits)) = checked {
        assert_eq!(candidate.range, site.range);
        assert_eq!(edits.len(), 1);
        assert_eq!(
            edits.first().map(|edit| edit.replacement.as_str()),
            Some("0.123_456_79")
        );
    }
}
