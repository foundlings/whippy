use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance};

fn site(source: &str) -> Option<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

fn facts(site: &Site, all_standard: bool) -> Facts {
    site.asks()
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(all_standard),
            provenance: Provenance::Source,
        })
        .collect()
}

#[test]
fn requires_one_adjacent_standard_hash_sequence() {
    let source = "fn f(b: impl std::hash::BuildHasher) { let mut hasher = b.build_hasher(); true.hash(&mut hasher); let _ = hasher.finish(); }";
    let positive_site = site(source);
    assert!(positive_site.is_some());
    if let Some(positive_site) = positive_site {
        assert!(positive_site.check(&facts(&positive_site, true)).is_some());
        assert!(positive_site.check(&facts(&positive_site, false)).is_none());
    }
    assert!(site("fn f(b: impl std::hash::BuildHasher) { let mut hasher = b.build_hasher(); true.hash(&mut hasher); true.hash(&mut hasher); let _ = hasher.finish(); }").is_none());
    assert!(site("fn f() { let mut hasher = custom::build_hasher(); true.hash(&mut hasher); let _ = hasher.finish(); }").is_none());
}
