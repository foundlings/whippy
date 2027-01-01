use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type, Want};

#[test]
fn asks_semantics_for_annotated_integer_binding_target() {
    let tree = SourceFile::parse(
        "fn main() { let value: u8 = 10; let _ = value as i32; let _ = value as i32; }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .expect("test fixture contains an annotated integer local");
    assert_eq!(site.target_question().want, Want::IntegerCastTarget);
    let facts: Facts = [Fact {
        ask: site.target_question(),
        answer: Answer::Type(Type::Integer("i32".to_owned())),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
}
