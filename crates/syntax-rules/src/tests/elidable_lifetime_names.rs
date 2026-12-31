use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn findings(source: &str) -> Vec<String> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .map(str::to_owned)
        .collect()
}

#[test]
fn finds_one_named_lifetime_used_only_in_the_impl_self_type() {
    let source = "trait Marker {}\nstruct Single<'a>(&'a u8);\nimpl<'a> Marker for Single<'a> {}\n";
    assert_eq!(findings(source), ["'a"]);
}

#[test]
fn excludes_repeated_bounded_and_where_constrained_lifetimes() {
    let source = "
        trait Marker {}
        struct Single<'a>(&'a u8);
        struct Pair<'a, 'b>(&'a u8, &'b u8);
        trait Borrow<'a> {}
        struct Owner;
        impl<'a> Marker for Single<'a> where Single<'a>: Marker {}
        impl<'a: 'static> Marker for Single<'a> {}
        impl<'a, 'b> Marker for Pair<'a, 'a> {}
        impl<'a> Borrow<'a> for Owner {}
        impl<'a> Owner {
            fn method(value: &'a u8) { let _ = value; }
        }
    ";
    assert!(findings(source).is_empty());
}

#[test]
fn supports_inherent_impls_and_ignores_method_lifetimes() {
    let source = "
        struct Single<'a>(&'a u8);
        impl<'a> Single<'a> {}
        struct Owned;
        impl Owned {
            fn method<'a>(value: &'a u8) -> &'a u8 { value }
        }
    ";
    assert_eq!(findings(source), ["'a"]);
}
