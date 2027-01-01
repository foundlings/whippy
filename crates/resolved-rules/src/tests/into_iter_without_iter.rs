use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn reports_the_written_into_iterator_impl_only_with_worker_evidence() {
    let source = SourceFile::parse(
        "impl<'a> std::iter::IntoIterator for &'a Values { type Item = &'a u8; type IntoIter = std::slice::Iter<'a, u8>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }",
        Edition::Edition2024,
    )
    .tree();
    let site = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .find(super::has_into_iter_method)
        .map(|implementation| super::lower(&implementation));
    assert!(site.is_some());
    let finding = site.as_ref().and_then(|site| {
        let facts = Facts::from_iter([Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]);
        site.check(&facts)
    });
    assert_eq!(
        finding.map(|finding| finding.candidate.lint.name),
        Some("clippy::into_iter_without_iter")
    );
}

#[test]
fn excludes_impls_without_a_written_into_iter_method() {
    let source = SourceFile::parse("impl Other for Values {}", Edition::Edition2024).tree();
    let implementation = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .next();
    assert!(
        !implementation
            .as_ref()
            .is_some_and(super::has_into_iter_method)
    );
}

#[test]
fn uses_the_mutable_method_name_for_mutable_references() {
    let source = SourceFile::parse(
        "impl<'a> std::iter::IntoIterator for &'a mut Values { type Item = &'a mut u8; type IntoIter = std::slice::IterMut<'a, u8>; fn into_iter(self) -> Self::IntoIter { self.0.iter_mut() } }",
        Edition::Edition2024,
    )
    .tree();
    let finding = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .find(super::has_into_iter_method)
        .map(|implementation| super::lower(&implementation))
        .and_then(|site| {
            let facts = Facts::from_iter([Fact {
                ask: site.ask(),
                provenance: Provenance::Source,
                answer: Answer::Holds(true),
            }]);
            site.check(&facts).map(|finding| finding.candidate.message)
        });
    assert_eq!(
        finding,
        Some("`IntoIterator` implemented for a reference type without an `iter_mut` method")
    );
}
