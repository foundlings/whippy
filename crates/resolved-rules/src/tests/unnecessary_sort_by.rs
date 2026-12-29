use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Origin, Type};

#[test]
fn recognizes_direct_comparison_only() {
    let source = SourceFile::parse(
        "fn run(mut values: Vec<i32>) { values.sort_by(|a, b| a.cmp(b)); values.sort_by(|a, b| b.cmp(a)); values.sort_unstable_by(|a, b| a.cmp(b)); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::MethodCallExpr::cast(node).and_then(|call| Site::lower(&call)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
}

#[test]
fn accepts_integer_vectors_with_an_allocator_type_argument() {
    let standard = Answer::Type(Type::Reference(Box::new(Type::Adt {
        origin: Origin::Builtin,
        path: "vec::Vec".to_owned(),
        arguments: vec![Type::Integer("isize".to_owned()), Type::Other],
    })));
    let non_integer = Answer::Type(Type::Adt {
        origin: Origin::Builtin,
        path: "vec::Vec".to_owned(),
        arguments: vec![Type::Other, Type::Other],
    });

    assert!(crate::container_type::is_primitive_vector(Some(&standard)));
    assert!(!crate::container_type::is_primitive_vector(Some(
        &non_integer
    )));
}
