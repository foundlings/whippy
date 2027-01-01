use crate::needless_collect::{self, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{NeedlessCollect, Want};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024).tree();
    parsed
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| needless_collect::Site::lower(&call))
        .collect()
}

#[test]
fn immediate_standard_consumer_shapes_are_selected() {
    let found = sites(
        "fn f(values: &[i32]) { let _ = values.iter().collect::<Vec<_>>().len(); let _ = values.iter().collect::<Vec<_>>().is_empty(); let _ = values.iter().collect::<Vec<_>>().contains(&1); let _ = values.iter().collect::<Vec<_>>()[0]; }",
    );
    assert_eq!(
        found.iter().map(|site| site.ask().want).collect::<Vec<_>>(),
        [
            Want::NeedlessCollect(NeedlessCollect::Length),
            Want::NeedlessCollect(NeedlessCollect::Empty),
            Want::NeedlessCollect(NeedlessCollect::Contains),
            Want::NeedlessCollect(NeedlessCollect::Index),
        ]
    );
}

#[test]
fn indirect_and_custom_consumers_are_not_selected() {
    let found = sites(
        "struct Custom; impl Custom { fn len(&self) -> usize { 0 } } fn f(values: &[i32]) { let items = values.iter().collect::<Vec<_>>(); let _ = items.len(); let _ = Custom.len(); }",
    );
    assert!(found.is_empty());
}

#[test]
fn direct_iterator_arguments_are_selected_with_their_argument_position() {
    let found = sites(
        "fn first(_: impl IntoIterator<Item = usize>) {} fn second<I: IntoIterator<Item = usize>>(_: Vec<usize>, _: I) {} fn third(_: (), _: usize, _: impl IntoIterator<Item = char>) {} fn f() { Vec::<u8>::new().extend((0..10).collect::<Vec<_>>()); first((0..10).collect::<Vec<_>>()); second((0..10).collect::<Vec<_>>(), (0..10).collect::<Vec<_>>()); third((), 0, ('a'..='z').collect::<Vec<_>>()); }",
    );
    assert_eq!(found.len(), 4);
    assert!(found.iter().all(|site| {
        site.ask().want == Want::NeedlessCollect(NeedlessCollect::IntoIteratorArgument)
    }));
}

#[test]
fn nested_and_indirect_iterator_arguments_are_not_selected() {
    let found = sites(
        "fn take(_: impl IntoIterator<Item = usize>) {} fn concrete(_: Vec<usize>) {} fn f() { take((0..10).collect::<Vec<_>>().into_iter()); concrete((0..10).collect::<Vec<_>>()); let items = (0..10).collect::<Vec<_>>(); take(items); }",
    );
    assert!(found.is_empty());
}
