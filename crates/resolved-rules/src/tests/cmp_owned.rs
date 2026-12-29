use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Origin, Type};

#[test]
fn requires_a_written_owned_conversion_beside_a_string_literal() {
    let parsed = SourceFile::parse(
        "fn f(value: &str) { let _ = value.to_owned() == \"value\"; let _ = value == \"value\"; }",
        Edition::Edition2024,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::lower(&node))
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
