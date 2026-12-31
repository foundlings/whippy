use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_direct_function_reference_parameters() {
    let source = SourceFile::parse(
        "fn read(_: &i32) {} fn write(_: &mut i32) {} fn f() { read(&mut 1); write(&mut 2); }",
        Edition::CURRENT,
    );
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
}


#[test]
fn checks_typed_parameter_receivers_with_exact_shared_and_mutable_shapes() {
    let source = SourceFile::parse(
        r#"
        struct Reader;
        impl Reader {
            fn idle(&self) {}
            fn read(&self, _: &i32) {}
            fn mutate_receiver(&mut self) {}
            fn take_mutable(&self, _: &mut i32) {}
        }
        struct Other;
        impl Other { fn read(&mut self, _: &mut i32) {} }
        fn f(mut reader: Reader, mut other: Other, mut value: i32) {
            (&mut reader).idle();
            (&mut reader).read(&mut value);
            (&mut reader).read((&mut value));
            reader.read((&mut value));
            reader.mutate_receiver();
            reader.take_mutable(&mut value);
            other.read(&mut value);
            let mut reader = Other;
            reader.read(&mut value);
        }
        "#,
        Edition::CURRENT,
    );
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 6);
}
