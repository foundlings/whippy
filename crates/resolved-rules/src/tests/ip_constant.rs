#![allow(clippy::expect_used, clippy::panic)]

use super::{AddressConstant, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance};

fn site(expression: &str) -> Option<Site> {
    let source = format!("fn f() {{ let _ = {expression}; }}");
    let parsed = SourceFile::parse(&source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

#[test]
fn recognizes_only_literal_standard_address_shapes() {
    assert_eq!(
        site("std::net::Ipv4Addr::new(127, 0, 0, 1)").map(|site| site.constant),
        Some(AddressConstant::Localhost)
    );
    assert_eq!(
        site("net::Ipv6Addr::new(0, 0, 0, 0, 0, 0, 0, 0)").map(|site| site.constant),
        Some(AddressConstant::Unspecified)
    );
    assert_eq!(
        site("Ipv4Addr::new(255, 255, 255, 255)").map(|site| site.constant),
        Some(AddressConstant::Broadcast)
    );
    assert!(site("Ipv4Addr::new(127, 0, 0, 2)").is_none());
    assert!(site("Ipv4Addr::new(value, 0, 0, 1)").is_none());
    let custom = site("Custom::new(127, 0, 0, 1)").expect("syntax alone cannot identify the owner");
    assert!(custom.check(&whippy_evidence::Facts::default()).is_none());
}

#[test]
fn requires_the_resolved_standard_type() {
    let Some(resolved_site) = site("Ipv4Addr::new(127, 0, 0, 1)") else {
        panic!("literal address site must lower");
    };
    let fact = Fact {
        ask: resolved_site.question(),
        provenance: Provenance::Source,
        answer: Answer::Listed(Some("net::ip_addr::Ipv4Addr".to_owned())),
    };
    let facts = [fact].into_iter().collect();
    assert_eq!(
        resolved_site
            .check(&facts)
            .map(|candidate| candidate.message),
        Some("hand-coded well-known IP address")
    );

    let Some(shadowed) = site("shadow::Ipv4Addr::new(127, 0, 0, 1)") else {
        panic!("same-spelled local address site must lower");
    };
    let facts = [Fact {
        ask: shadowed.question(),
        provenance: Provenance::Source,
        answer: Answer::Listed(Some("control::shadow::Ipv4Addr".to_owned())),
    }]
    .into_iter()
    .collect();
    assert!(shadowed.check(&facts).is_none());
}
