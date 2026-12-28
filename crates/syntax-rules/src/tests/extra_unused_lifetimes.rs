use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn observes_only_uses_in_the_owning_signature() {
    let source = "
        fn f<'missing, 'used>(_: &'used u8, _: impl for<'also_missing> Fn(u8)) {
            let _: Option<&'missing u8> = None;
        }
        fn used<'used, T: Into<&'used str>>() {}
        impl<'impl_only: 'static> Widget {}
        impl<'used_in_method> Widget {
            fn method() { let _: Option<&'used_in_method u8> = None; }
        }
        impl<'nested_only> Widget {
            fn method_with_item() { fn nested<'nested_only>(_: &'nested_only u8) {} }
        }
        trait Required { fn f<'also_unused>(); }
        impl Required for () { fn f<'required>() {} }
    ";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let labels: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert_eq!(
        labels,
        [
            "'missing",
            "'also_missing",
            "'impl_only",
            "'nested_only",
            "'also_unused"
        ]
    );
}
