use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Origin, Type};

#[test]
fn only_retains_the_empty_string_constructor_shape() {
    let parsed = SourceFile::parse(
        "fn f(_: &str, _: &String) { f(&String::new(), &String::new()); f(\"\", &String::new()); }",
        Edition::Edition2024,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .next();
    let string = Type::Adt {
        origin: Origin::Builtin,
        path: "string::String".to_owned(),
        arguments: Vec::new(),
    };
    assert!(site.is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(
            &site,
            true,
            string.clone(),
        ))
        .is_some()
            && site
                .check(&crate::option_transform::test_facts(&site, false, string))
                .is_none()
    }));
}
