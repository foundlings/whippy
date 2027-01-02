use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_matching_standard_origin_and_path() {
    let source =
        "use std::vec::Vec; type Token = std::option::Option<u8>; use std::{rc::Rc, sync::Arc};";
    let tree = SourceFile::parse(source, Edition::CURRENT).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|n| super::Site::lower(&n))
        .collect();
    assert_eq!(sites.len(), 2);
    for (site, expected, wrong) in sites
        .iter()
        .zip(["alloc::vec::Vec", "core::option::Option"])
        .zip(["core::vec::Vec", "alloc::option::Option"])
        .map(|((s, e), w)| (s, e, w))
    {
        assert!(site.check(&Facts::default()).is_none());
        for path in [expected, wrong, "core::cmp::Ordering"] {
            let facts = Facts::from_iter([Fact {
                ask: site.ask(),
                answer: Answer::Listed(Some(path.into())),
                provenance: Provenance::Source,
            }]);
            assert_eq!(site.check(&facts).is_some(), path == expected);
        }
    }
}
