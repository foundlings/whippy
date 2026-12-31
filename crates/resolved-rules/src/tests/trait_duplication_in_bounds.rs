use crate::trait_duplication_in_bounds::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn asks_worker_about_one_written_bound_list() {
    let source = SourceFile::parse(
        "fn repeated<T: Clone + Clone>() {} fn different<T: Clone, U: Clone>() {}",
        Edition::Edition2024,
    )
    .tree();
    let sites: Vec<_> = source
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else {
        return;
    };
    assert_eq!(site.question().want, Want::TraitBoundDuplicates);
    let facts = Facts::from_iter([Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::Spans(vec![whippy_evidence::Span {
            start: u32::from(site.range.start()),
            end: u32::from(site.range.end()),
        }]),
    }]);
    assert!(site.check(&facts).is_some());
}

#[test]
fn leaves_trait_objects_outside_the_single_bound_list_scope() {
    let source = SourceFile::parse(
        "fn object(value: &(dyn Send + Send)) {}",
        Edition::Edition2024,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(ast::TypeBoundList::cast)
        .filter_map(|list| Site::lower(list.syntax()))
        .count();
    assert_eq!(sites, 0);
}

#[test]
fn leaves_associated_bindings_and_projected_subjects_outside_scope() {
    let source = SourceFile::parse(
        "fn associated<T: Iterator<Item: Clone + Clone>>() {} fn projected<T: Iterator>() where T::Item: Clone + Clone {}",
        Edition::Edition2024,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(ast::TypeBoundList::cast)
        .filter_map(|list| Site::lower(list.syntax()))
        .count();
    assert_eq!(sites, 0);
}
