use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Origin, Type};

fn option_type() -> Type {
    Type::Adt {
        origin: Origin::Builtin,
        path: "option::Option".to_owned(),
        arguments: vec![Type::Reference(Box::new(Type::Integer("u8".to_owned())))],
    }
}

#[test]
fn requires_the_standard_method_and_option_result() {
    let parsed = SourceFile::parse(
        "fn f(value: Option<&u8>) { let _ = value.as_deref(); }",
        Edition::Edition2024,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node));
    assert!(site.is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(
            &site,
            true,
            option_type(),
        ))
        .is_some()
            && site
                .check(&crate::option_transform::test_facts(
                    &site,
                    false,
                    option_type(),
                ))
                .is_none()
    }));
}
