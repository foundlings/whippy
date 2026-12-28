use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{ImplementationCheck, Want};

#[test]
fn automatically_derived_implementations_are_not_queried() {
    let source = SourceFile::parse(
        "#[automatically_derived] impl PartialOrd for Generated {}
         #[allow(dead_code)] impl PartialOrd for Manual {}",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .filter_map(|item| super::lower(&item))
        .collect();
    let [site] = sites.as_slice() else {
        assert_eq!(sites.len(), 1);
        return;
    };
    assert_eq!(
        site.ask().want,
        Want::TraitImplementation(ImplementationCheck::PartialOrdOnOrd)
    );
    assert_eq!(
        source
            .syntax()
            .text()
            .slice(site.active_range())
            .to_string(),
        "impl PartialOrd for Manual {}"
    );
}
