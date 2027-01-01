use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_impl_trait_parameters_on_public_free_and_inherent_functions() {
    let text = "pub fn take(_: impl Copy) {}\n\
        pub fn pair<T: Clone>(_: T, _: impl Clone) {}\n\
        struct Holder;\n\
        impl Holder { pub fn show(_: impl std::fmt::Debug) {} fn hidden(_: impl Copy) {} }\n\
        impl Clone for Holder { fn clone(&self) -> Self { Self } }\n\
        fn private(_: impl Copy) {}\n\
        pub(crate) fn restricted(_: impl Copy) {}\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let functions = tree
        .syntax()
        .descendants()
        .filter_map(ra_ap_syntax::ast::Fn::cast)
        .filter_map(|function| {
            let node = function.syntax().clone();
            let findings = super::check(&node);
            (!findings.is_empty()).then_some(findings)
        })
        .flatten()
        .collect::<Vec<_>>();
    assert_eq!(functions.len(), 3);
    assert_eq!(functions[0].2, "<{ /* Generic name */ }: Copy>");
    assert_eq!(functions[1].2, ", { /* Generic name */ }: Clone");
    assert_eq!(functions[2].2, "<{ /* Generic name */ }: std::fmt::Debug>");
}
