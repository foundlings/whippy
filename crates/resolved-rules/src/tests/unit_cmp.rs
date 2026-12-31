use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn asks_left_operand_and_requires_unit_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { let _ = left() == right(); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("comparison missing")?;
    let asks: Vec<_> = site.asks().collect();
    assert_eq!(asks.len(), 1);
    assert!(site.check(&Facts::default()).is_none());
    let facts = asks
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn lowers_standard_assertions_and_excludes_explicit_unit_macros() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        r#"
fn unit() {}
fn f() {
    assert_eq!({ unit(); }, unit());
    debug_assert_eq!({ unit(); }, unit());
    assert_ne!({ unit(); }, unit());
    debug_assert_ne!({ unit(); }, unit());
    assert_eq!(1, 2);
    assert_eq!(unit(), ());
    macro_rules! assert_eq { ($left:expr, $right:expr) => { () }; }
    assert_eq!(unit(), unit());
}
"#,
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 6);
    for site in sites.iter().take(4) {
        let asks: Vec<_> = site.asks().collect();
        assert_eq!(asks.len(), 1);
        assert!(site.check(&Facts::default()).is_none());
    }
    let shadowed = sites.last().ok_or("shadowed macro site missing")?;
    let asks: Vec<_> = shadowed.asks().collect();
    assert_eq!(asks.len(), 1);
    let facts = asks
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(false),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(shadowed.check(&facts).is_none());
    Ok(())
}
