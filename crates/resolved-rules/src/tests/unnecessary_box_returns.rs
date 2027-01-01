use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_private_function_return_types_and_asks_for_resolved_evidence() {
    let source = "trait Build { fn make() -> Box<u16>; } struct Local; impl Build for Local { fn make() -> Box<u16> { Box::new(1) } } impl Local { fn make() -> Box<u16> { Box::new(1) } } fn make() -> Box<u16> { Box::new(1) }";
    let sites = sites(source);
    assert_eq!(sites.len(), 3);
    for site in &sites {
        assert_eq!(site.ask().want, Want::SmallBoxReturn);
    }
}

#[test]
fn check_uses_the_resolved_payload_for_message_and_replacement() -> Result<(), &'static str> {
    let source = "fn make<T>() -> Box<Vec<T>> { loop {} }";
    let sites = sites(source);
    let site = sites
        .first()
        .ok_or("missing expected site, edit or diagnostic")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Listed(Some("std::vec::Vec<T>".to_owned())),
    }]
    .into_iter()
    .collect::<Facts>();
    let (candidate, message, edit) = site
        .check(&facts)
        .ok_or("missing expected site, edit or diagnostic")?;
    assert_eq!(candidate.range, site.range);
    assert_eq!(message, "boxed return of the sized type `std::vec::Vec<T>`");
    assert_eq!(edit.range, site.range);
    assert_eq!(edit.replacement, "std::vec::Vec<T>");
    Ok(())
}

#[test]
fn excludes_exports_trait_implementations_closures_and_box_named_functions() {
    let source = "trait Build { fn make() -> Box<u8>; } struct Local; impl Build for Local { fn make() -> Box<u8> { Box::new(1) } } pub fn exported() -> Box<u8> { Box::new(1) } fn toolbox() -> Box<u8> { Box::new(1) } fn closure() { let _ = || -> Box<u8> { Box::new(1) }; }";
    let sites = sites(source);
    assert_eq!(sites.len(), 1);
}

#[test]
fn known_negative_evidence_does_not_report() -> Result<(), &'static str> {
    let sites = sites("fn make() -> Box<u8> { Box::new(1) }");
    let site = sites
        .first()
        .ok_or("missing expected site, edit or diagnostic")?;
    let facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Listed(None),
    }]
    .into_iter()
    .collect::<Facts>();
    assert!(site.check(&facts).is_none());
    Ok(())
}
