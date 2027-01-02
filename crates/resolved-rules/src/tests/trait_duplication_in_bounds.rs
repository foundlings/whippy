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

#[test]
fn finds_matching_bounds_across_function_and_trait_lists() {
    let source = SourceFile::parse(
        "trait Item: Clone + Default { fn make() where Self: Default; fn copy() where Self: Clone + Default; fn other() where Self: Send; } trait Stream: Iterator<Item = u8> { fn extra() where Self: Iterator<Item = u8>; } trait AnyStream: Iterator { fn different() where Self: Iterator<Item = u16>; } fn repeat<T: Clone + Default>() where T: Clone, T: Default {} fn distinct<T: Clone>() where T: Default {}",
        Edition::Edition2024,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .flat_map(|node| Site::cross_list(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 6);
    for site in &sites {
        let question = site.question();
        assert!(matches!(question.want, Want::RepeatedTraitBound(_)));
        let facts = Facts::from_iter([Fact {
            ask: question,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]);
        assert!(site.check(&facts).is_some());
    }
}

#[test]
fn cross_list_sites_reject_distinct_and_mismatched_simple_bounds() {
    let source = SourceFile::parse(
        "trait Different: Clone { fn method() where Self: Send; } trait Mismatch: Iterator<Item = u8> { fn method() where Self: Iterator<Item = u16>; } fn distinct<T: Clone>() where T: Send {}",
        Edition::Edition2024,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .flat_map(|node| Site::cross_list(&node))
        .collect::<Vec<_>>();
    assert!(sites.is_empty());
}

#[test]
fn borrowed_objects_require_three_plain_traits_and_preserve_first_spellings() {
    let text = "fn f(_: &mut ((dyn Debug + Transfer + Sync + Send)), _: Box<dyn Debug + Send + Send>, _: &(dyn Debug + Send + 'static), _: &(dyn Iterator<Item=u8> + Send + Send)) {}";
    let parsed = SourceFile::parse(text, Edition::Edition2024);
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|n| Site::lower(&n))
        .collect();
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else { return };
    let end = u32::from(site.range.end());
    let facts = Facts::from_iter([Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::Spans(vec![whippy_evidence::Span {
            start: end - 4,
            end,
        }]),
    }]);
    assert_eq!(
        site.object_edit(&facts).as_deref(),
        Some("Debug + Transfer + Sync")
    );
    assert!(site.object_edit(&Facts::default()).is_none());
}

#[test]
fn projected_where_pair_requires_resolved_equality_and_preserves_the_first_bound() {
    let parsed = SourceFile::parse(
        "fn read<T, U: ToOwned>() where T: Walk<Item = U::Owned> + IntoIterator<Item=U::Owned> {}",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else { return };
    assert!(matches!(site.question().want, Want::RepeatedTraitBound(_)));
    for equal in [true, false] {
        let facts = Facts::from_iter([Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::Holds(equal),
        }]);
        let finding = site.pair_finding(&facts);
        assert_eq!(
            finding.map(|(_, edit)| edit),
            equal.then_some("Walk<Item = U::Owned>")
        );
    }
    assert!(site.pair_finding(&Facts::default()).is_none());
}

#[test]
fn different_projections_and_comments_do_not_offer_pair_replacements() {
    for right in [
        "Other::Owned",
        "U::Different",
        "/* keep */ U::Owned",
        "U::Owned<'a>",
    ] {
        let text =
            format!("fn f<T, U, Other>() where T: Walk<Item=U::Owned> + Walk<Item={right}> {{}}");
        let parsed = SourceFile::parse(&text, Edition::Edition2024);
        for site in parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|n| Site::lower(&n))
        {
            assert!(
                !matches!(site.question().want, Want::RepeatedTraitBound(_)),
                "{text}"
            );
        }
    }
}

#[test]
fn paired_const_bounds_require_matching_modifiers_and_plain_names() {
    for (bounds, paired) in [
        ("[const] Alias + [const] Measure", true),
        ("[const] Measure + Measure", false),
        ("Measure + [const] Measure", false),
        ("[const] Measure<T> + [const] Measure<T>", false),
        ("[const] Measure + /* keep */ [const] Measure", false),
        ("[const] Measure + [const] Measure + Other", false),
    ] {
        let input = format!("const fn f<T: {bounds}>() {{}}");
        let parsed = SourceFile::parse(&input, Edition::Edition2024);
        let questions = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|n| Site::lower(&n))
            .filter(|site| matches!(site.question().want, Want::RepeatedTraitBound(_)))
            .count();
        assert_eq!(questions, usize::from(paired), "{bounds}");
    }
}

#[test]
fn associated_constants_require_one_matching_decimal_equality() {
    for (bounds, paired) in [
        ("Cap<LIMIT = 4> + Capacity<LIMIT = 4>", true),
        ("Cap<LIMIT = 4> + Cap<LIMIT = 5>", false),
        ("Cap<LIMIT = 4> + Cap<WIDTH = 4>", false),
        ("Cap<LIMIT = 4u8> + Cap<LIMIT = 4u8>", false),
        ("Cap<LIMIT = {4}> + Cap<LIMIT = {4}>", false),
        ("Cap<T, LIMIT = 4> + Cap<T, LIMIT = 4>", false),
        ("Cap<LIMIT = 4> + /* retain */ Cap<LIMIT = 4>", false),
        ("Cap<LIMIT = 4> + ?Cap<LIMIT = 4>", false),
    ] {
        let input = format!("fn f<T>() where T: {bounds} {{}}");
        let parsed = SourceFile::parse(&input, Edition::Edition2024);
        let questions = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|n| Site::lower(&n))
            .filter(|site| matches!(site.question().want, Want::RepeatedTraitBound(_)))
            .count();
        assert_eq!(questions, usize::from(paired), "{bounds}");
    }
}
