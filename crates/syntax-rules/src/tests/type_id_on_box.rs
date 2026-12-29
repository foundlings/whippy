use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn checks_written_box_trait_object_and_ignores_other_receivers() {
    let tree = SourceFile::parse("use std::any::Any; fn f() { let boxed: Box<dyn Any> = Box::new(1); let _ = boxed.type_id(); let value: &dyn Any = &1; let _ = value.type_id(); }", Edition::CURRENT).tree();
    assert_eq!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .count(),
        1
    );
}
