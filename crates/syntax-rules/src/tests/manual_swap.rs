#![allow(clippy::expect_used)]

use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn count(source: &str) -> usize {
    let nodes = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants();
    nodes.filter_map(|node| check(&node)).count()
}

#[test]
fn requires_the_assignment_shape() {
    assert_eq!(
        count("fn f(mut x: i32, mut y: i32) { x ^= y; y ^= x; x ^= y; }"),
        1
    );
    assert_eq!(
        count("fn f(mut x: i32, mut y: i32) { let save = x; x = y; y = save + 1; }"),
        0
    );
}

#[test]
fn supports_array_indices_but_respects_const_version_overrides() {
    assert_eq!(
        count("fn f(mut x: [i32; 3], i: usize) { let save = x[i]; x[i] = x[i+1]; x[i+1] = save; }"),
        1
    );
    assert_eq!(
        count(
            "#[clippy::msrv = \"1.84\"] const fn f(mut x: i32, mut y: i32) { let save = x; x = y; y = save; }"
        ),
        0
    );
    assert_eq!(
        count(
            "#[clippy::msrv = \"1.85\"] const fn f(mut x: i32, mut y: i32) { let save = x; x = y; y = save; }"
        ),
        1
    );
}

#[test]
fn lowers_literal_vector_swaps_and_rejects_non_swap_shapes() -> Result<(), &'static str> {
    use super::Site;

    let source = "fn f(mut v: Vec<i32>) { let t = v[0]; v[0] = v[1]; v[1] = t; }";
    let root = SourceFile::parse(source, Edition::Edition2024);
    let site = root
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("the literal vector swap should lower")?;
    assert_eq!(
        site.message,
        "this looks like you are swapping elements of `v` manually"
    );
    assert_eq!(site.replacement, "v.swap(0, 1);");

    assert_eq!(
        count("fn f(mut v: Vec<i32>, i: usize, j: usize) { let t = v[i]; v[i] = v[j]; v[j] = t; }"),
        0
    );
    assert_eq!(
        count("fn f(mut v: Vec<i32>) { let t = v[0]; v[0] += v[1]; v[1] = t; }"),
        0
    );
    Ok(())
}

#[test]
fn lowers_fields_on_a_tuple_held_mutable_record_reference() -> Result<(), &'static str> {
    use super::Site;

    let source = "struct Pair { x: i32, y: i32 } struct Holder<'a>(&'a mut Pair); fn f(p: &mut Pair) { let s = Holder(p); let t = s.0.x; s.0.x = s.0.y; s.0.y = t; }";
    let root = SourceFile::parse(source, Edition::Edition2024);
    let site = root
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("the tuple-held record swap should lower")?;
    assert_eq!(
        site.message,
        "this looks like you are swapping `s.0.x` and `s.0.y` manually"
    );
    assert_eq!(site.replacement, "std::mem::swap(&mut s.0.x, &mut s.0.y);");
    Ok(())
}
