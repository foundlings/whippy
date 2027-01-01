use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Origin, Type};

#[test]
fn requires_one_none_operand_and_an_option_expression() {
    let parsed = SourceFile::parse(
        "fn f(value: Option<u8>) { let _ = value == None; let _ = value != None; let _ = value == 0; }",
        Edition::Edition2024,
    );
    let count = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .count();
    assert_eq!(count, 2);
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node));
    let option = Type::Adt {
        origin: Origin::Builtin,
        path: "option::Option".to_owned(),
        arguments: vec![Type::Integer("u8".to_owned())],
    };
    assert!(site.is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(
            &site,
            true,
            option.clone(),
        ))
        .is_some()
            && site
                .check(&crate::option_transform::test_facts(&site, false, option))
                .is_none()
    }));
    let shadowed = SourceFile::parse(
        "fn f(value: Option<u8>, None: Option<u8>) { let _ = value == None; }",
        Edition::Edition2024,
    );
    let shadowed_site = shadowed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node));
    let shadowed_option = Type::Adt {
        origin: Origin::Builtin,
        path: "option::Option".to_owned(),
        arguments: vec![Type::Integer("u8".to_owned())],
    };
    assert!(shadowed_site.is_some_and(|site| {
        site.check(&crate::option_transform::test_facts(
            &site,
            false,
            shadowed_option,
        ))
        .is_none()
    }));
}

#[test]
fn replaces_borrowed_none_comparisons_and_rejects_ordering() {
    let parsed = SourceFile::parse(
        "fn f(x: &&Option<u8>, y: &Option<u8>) { let _ = x == &&None; let _ = &&None != x; let _ = &None != *x; let _ = y == &None; let _ = y < &None; }",
        Edition::Edition2024,
    );
    let replacements: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::replacement(&node))
        .collect();
    assert_eq!(replacements.len(), 4);
    assert!(replacements[0].ends_with(".is_none()"));
    assert!(replacements[1].ends_with(".is_some()"));
    assert!(replacements[2].ends_with(".is_some()"));
    assert!(replacements[3].ends_with(".is_none()"));
}
