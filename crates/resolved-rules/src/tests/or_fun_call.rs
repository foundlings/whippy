use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::Want;

#[test]
fn lowers_the_reviewed_direct_fallback_shapes() {
    let source = SourceFile::parse(
        r#"
        fn make<T>() -> T { loop {} }
        struct FakeDefault;
        impl FakeDefault { fn default() -> Self { Self } }
        struct Foo;
        impl Foo { fn new() -> Self { Self } }
        fn cases(
            option: Option<Vec<u8>>,
            result: Result<Vec<u8>, ()>,
            map_or: Option<u8>,
            result_map_or: Result<u8, ()>,
            slot: &mut Option<u8>,
        ) {
            option.unwrap_or(make());
            option.unwrap_or(Vec::with_capacity(12));
            result.unwrap_or(make());
            result.unwrap_or(Vec::with_capacity(12));
            None::<FakeDefault>.unwrap_or(<FakeDefault>::default());
            None::<Foo>.unwrap_or(Foo::new());
            Some(String::from("a")).or(Some(String::from("b")));
            map_or.map_or(make(), |_| 0);
            map_or.map_or(make(), |value| value);
            result_map_or.map_or(make(), |_| 0);
            result_map_or.map_or(make(), |value| value);
            slot.get_or_insert(make());
            map_or.and(make());
            result_map_or.and(make());
        }
        "#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(super::lower)
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 14);
    assert!(sites.iter().all(|site| {
        site.questions()
            .any(|ask| ask.want == Want::EagerFallback)
    }));
}

#[test]
fn ignores_non_fallback_methods_and_non_call_values() {
    let source = SourceFile::parse(
        r#"
        fn cases(option: Option<u8>, values: Vec<u8>) {
            option.unwrap_or(0);
            option.unwrap_or_else(|| 1);
            option.unwrap_or(values[0]);
            values.into_iter().next();
            option.unwrap_or_default();
        }
        "#,
        Edition::Edition2024,
    );
    let count = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(super::lower)
        .count();
    assert_eq!(count, 0);
}
