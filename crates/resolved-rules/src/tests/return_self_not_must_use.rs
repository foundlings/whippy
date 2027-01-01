use crate::return_self_not_must_use::{self, Method};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_public_receiver_methods_returning_self() {
    let source = SourceFile::parse(
        "pub struct Style; pub trait CopyStyle { fn copy_style(&self) -> Self; fn view(&self) -> &Self; } impl Style { pub fn lighter(&self) -> Self { Self } pub fn into_dark(self) -> Self { self } fn private(&self) -> Self { Self } pub fn new() -> Self { Self } pub fn view(&self) -> &Self { self } #[must_use] pub fn bold(&self) -> Self { Self } } impl CopyStyle for Style { fn copy_style(&self) -> Self { self } }",
        Edition::Edition2024,
    )
    .tree();
    let methods = source
        .syntax()
        .descendants()
        .filter_map(|node| Method::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(methods.len(), 3);
    for site in methods {
        assert!(site.range.start() < site.range.end());
        let facts: Facts = [Fact {
            ask: site.ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(return_self_not_must_use::check(site, &facts).is_some());
        assert!(return_self_not_must_use::check(site, &Facts::default()).is_none());
    }
}
