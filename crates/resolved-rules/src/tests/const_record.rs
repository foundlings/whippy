use ra_ap_syntax::{AstNode, ast::HasName};
use ra_ap_syntax::{Edition, SourceFile, ast};

fn minimum(source: &str, method: &str) -> Option<(u32, u32)> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .find(|function| function.name().is_some_and(|name| name.text() == method))
        .and_then(|function| super::minimum(&function))
}

#[test]
fn recognizes_simple_integer_and_none_record_constructors() {
    assert_eq!(
        minimum(
            "struct Point { x: i32 } impl Point { fn origin() -> Self { Self { x: 0 } } }",
            "origin"
        ),
        Some((1, 46))
    );
    assert_eq!(
        minimum(
            "struct Slot<T> { item: Option<T> } impl<T> Slot<T> { fn empty() -> Self { Self { item: None } } }",
            "empty"
        ),
        Some((1, 46))
    );
}

#[test]
fn recognizes_one_owned_argument_moved_into_a_record_field() {
    assert_eq!(
        minimum(
            "struct Batch { values: Vec<String> } impl Batch { fn wrap(values: Vec<String>) -> Self { Self { values } } }",
            "wrap"
        ),
        Some((1, 46))
    );
    assert_eq!(
        minimum(
            "struct Batch { values: Vec<String>, count: usize } impl Batch { fn named(items: Vec<String>) -> Self { Self { values: items, count: 0 } } }",
            "named"
        ),
        Some((1, 46))
    );
}

#[test]
fn positive_trait_bounds_raise_the_minimum() {
    assert_eq!(
        minimum(
            "trait Limit {} struct Slot<T: Limit> { item: Option<T> } impl<T: Limit> Slot<T> { fn empty() -> Self { Self { item: None } } }",
            "empty"
        ),
        Some((1, 61))
    );
}

#[test]
fn lifetime_and_maybe_sized_bounds_do_not_raise_the_minimum() {
    assert_eq!(
        minimum(
            "struct View<T: ?Sized + 'static> { item: Option<&'static T> } impl<T: ?Sized + 'static> View<T> { fn blank() -> Self { Self { item: None } } }",
            "blank"
        ),
        Some((1, 46))
    );
}

#[test]
fn distinguishes_plain_moves_from_trait_impls_and_complex_bodies() {
    assert_eq!(
        minimum(
            "struct Point { x: i32 } trait Factory { fn build() -> Self; } impl Factory for Point { fn build() -> Self { Self { x: 1 } } }",
            "build"
        ),
        None
    );
    assert_eq!(
        minimum(
            "struct Point { x: i32 } impl Point { fn with(x: i32) -> Self { Self { x } } fn computed() -> Self { Self { x: std::process::id() as i32 } } }",
            "with"
        ),
        Some((1, 46))
    );
    assert_eq!(
        minimum(
            "struct Point<T> { x: T } impl<T> Point<T> { fn generic(x: T) -> Self { Self { x } } }",
            "generic"
        ),
        None
    );
    assert_eq!(
        minimum(
            "struct Point { x: i32 } impl Point { fn computed() -> Self { Self { x: std::process::id() as i32 } } }",
            "computed"
        ),
        None
    );
    assert_eq!(
        minimum(
            "struct Batch { values: Vec<String> } impl Batch { fn discarded(values: Vec<String>) -> Self { Self { values: Vec::new() } } }",
            "discarded"
        ),
        None
    );
    assert_eq!(
        minimum(
            "struct Batch { values: Vec<String> } impl Batch { fn borrowed(values: &Vec<String>) -> Self { Self { values: values.clone() } } }",
            "borrowed"
        ),
        None
    );
    assert_eq!(
        minimum(
            "struct Batch { values: Vec<String>, other: Vec<String> } impl Batch { fn duplicate(values: Vec<String>) -> Self { Self { values, other: values } } }",
            "duplicate"
        ),
        None
    );
}
