use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

fn findings(source: &str) -> Vec<String> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    tree.syntax()
        .descendants()
        .filter(|node| ast::Fn::can_cast(node.kind()))
        .filter_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect()
}

#[test]
fn reports_private_inherent_unused_receivers_including_typed_receivers() {
    let source = "struct Unit; impl Unit {\n\
        fn by_value(self) {}\n\
        fn shared(&self) {}\n\
        fn mutable(&mut self) {}\n\
        fn boxed(self: Box<Self>) {}\n\
        fn pinned(self: std::pin::Pin<&Self>) {}\n\
        pub fn public_method_on_private_type(self) {}\n\
        fn with_argument(&self, value: u8) -> u8 { value }\n\
        fn associated(&self) { Self::helper(); }\n\
        fn helper() {}\
    }";
    assert_eq!(
        findings(source),
        [
            "self",
            "&self",
            "&mut self",
            "self: Box<Self>",
            "self: std::pin::Pin<&Self>",
            "self",
            "&self",
            "&self",
        ]
    );
}

#[test]
fn excludes_trait_methods_visible_methods_receiver_uses_and_macro_bodies() {
    let source = "struct Unit; impl Unit {\n\
        fn used(&self) { let _ = self; }\n\
        fn captured(&self) { capture!(self); }\n\
        fn macro_generated_use(&self) { hidden!(); }\
    }\
    pub struct Public;\
    impl Public { pub fn visible(&self) {} }\
    trait Contract { fn declared(&self); }\
    impl Contract for Unit { fn declared(&self) {} }";
    assert!(findings(source).is_empty());
}
