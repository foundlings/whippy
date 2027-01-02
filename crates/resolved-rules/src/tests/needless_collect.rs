use crate::needless_collect::{self, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{NeedlessCollect, Want};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024).tree();
    parsed
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| {
            needless_collect::Site::lower(&call)
                .or_else(|| needless_collect::Site::lower_indirect(&call))
        })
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
fn direct_edits_cover_deref_wrapped_empty_and_contains_consumers() {
    let found = sites(
        "struct Bag<T>(Vec<T>); impl<T> std::ops::Deref for Bag<T> { type Target = Vec<T>; fn deref(&self) -> &Vec<T> { &self.0 } } fn f(values: &[i32]) { let _ = values.iter().collect::<Bag<_>>().is_empty(); let _ = values.iter().collect::<Bag<_>>().contains(&&7); }",
    );
    assert_eq!(
        found
            .iter()
            .filter_map(Site::direct_edit)
            .map(|edit| edit.replacement.as_str())
            .collect::<Vec<_>>(),
        ["next().is_none()", "any(|x| x == &7)"]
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
fn both_concrete_and_bounded_arguments_request_semantic_evidence() {
    let found = sites(
        "fn first(_: impl IntoIterator<Item = usize>) {} fn second<I: IntoIterator<Item = usize>>(_: Vec<usize>, _: I) {} fn third(_: (), _: usize, _: impl IntoIterator<Item = char>) {} fn f() { Vec::<u8>::new().extend((0..10).collect::<Vec<_>>()); first((0..10).collect::<Vec<_>>()); second((0..10).collect::<Vec<_>>(), (0..10).collect::<Vec<_>>()); third((), 0, ('a'..='z').collect::<Vec<_>>()); }",
    );
    assert_eq!(found.len(), 5);
    assert!(found.iter().all(|site| {
        site.ask().want == Want::NeedlessCollect(NeedlessCollect::IntoIteratorArgument)
    }));
}

#[test]
fn nested_and_indirect_iterator_arguments_are_not_selected() {
    let found = sites(
        "fn take(_: impl IntoIterator<Item = usize>) {} fn f() { take((0..10).collect::<Vec<_>>().into_iter()); let items = (0..10).collect::<Vec<_>>(); take(items); }",
    );
    assert!(found.is_empty());
}

#[test]
fn loop_headers_and_separated_membership_queries_are_selected() {
    let found = sites(
        r#"
        fn range(values: &[usize]) {
            let items = values.iter().collect::<Vec<_>>();
            for _ in 0..items.len() { break; }
        }
        fn comparison(values: &[usize]) {
            let mut checked = values.iter().collect::<Vec<_>>();
            while 1 == checked.len() { break; }
        }
        fn condition(values: &[usize]) {
            let mut maybe = values.iter().collect::<Vec<_>>();
            while let Some(i) = Some(maybe.len()) { let _ = i; break; }
        }
        fn test(values: &[usize], n: usize) {
            let first = values.iter().map(|value| value + 1).collect::<Vec<_>>();
            let independent = values.iter().map(|value| value + 1).collect::<Vec<_>>();
            if n < 3 { first.contains(&n); }
        }
    "#,
    );
    assert_eq!(
        found
            .iter()
            .filter(|site| site.ask().want == Want::NeedlessCollect(NeedlessCollect::Indirect))
            .count(),
        4
    );
}

#[test]
fn loop_queries_reject_later_uses_and_nested_consumers() {
    let found = sites(
        "fn f(values: &[usize]) { let later = values.iter().collect::<Vec<_>>(); for _ in 0..later.len() { break; } let _ = later.len(); let nested = values.iter().collect::<Vec<_>>(); for _ in 0..1 { for _ in 0..nested.len() { break; } } }",
    );
    assert!(
        found
            .iter()
            .all(|site| site.ask().want != Want::NeedlessCollect(NeedlessCollect::Indirect))
    );
}

#[test]
fn separated_membership_rejects_mutation_and_arbitrary_intervening_work() {
    let found = sites(
        "fn f(values: &[usize], n: usize, state: &mut usize) { let changed = values.iter().collect::<Vec<_>>(); let independent = values.iter().map(|value| value + 1).collect::<Vec<_>>(); state.push(1); if changed.contains(&n) { let _ = independent.len(); } let mutated = values.iter().collect::<Vec<_>>(); let independent_again = values.iter().collect::<Vec<_>>(); mutated.push(3); if mutated.contains(&n) { let _ = independent_again.len(); } }",
    );
    assert!(
        found
            .iter()
            .all(|site| site.ask().want != Want::NeedlessCollect(NeedlessCollect::Indirect))
    );
}

#[test]
fn loop_header_rejects_implicit_macro_capture() {
    let found = sites(
        "fn f(values: &[usize]) { let captured = values.iter().collect::<Vec<_>>(); for _ in 0..captured.len() { println!(\"{captured:?}\"); } }",
    );
    assert!(
        found
            .iter()
            .all(|site| site.ask().want != Want::NeedlessCollect(NeedlessCollect::Indirect))
    );
}

#[test]
fn skip_non_tail_headers_and_effectful_iterators() {
    let found = sites(
        r#"
        fn test(values: &[usize], state: &mut usize) {
            let trailing = values.iter().collect::<Vec<_>>();
            for _ in 0..trailing.len() { break; }
            let effect = values.iter().map(|v| { *state += 1; *v }).collect::<Vec<_>>();
            for _ in 0..effect.len() { break; }
        }
    "#,
    );
    assert!(found.is_empty());
}
