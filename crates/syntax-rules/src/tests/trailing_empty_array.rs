use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn uses_only_last_fields_with_the_default_representation_outside_tests() {
    let parsed = SourceFile::parse(
        "struct Named { tag: u8, payload: [u8; (0x0_usize)] }
         struct Tuple(u8, [u8; 0]);
         struct Header([u8; 0], u8);
         struct Nonempty([u8; 1]);
         #[repr(align(8))] struct Aligned([u8; 0]);
         #[cfg(test)] mod checks { struct TestOnly([u8; 0]); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let found: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| match super::lower(&node) {
            Some(super::Length::Literal(candidate)) => Some(candidate),
            _ => None,
        })
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        found,
        [
            "struct Named { tag: u8, payload: [u8; (0x0_usize)] }",
            "struct Tuple(u8, [u8; 0]);",
        ]
    );
}

#[test]
fn requires_a_resolved_zero_for_nonliteral_lengths() {
    use whippy_evidence::{Answer, Constant, Fact, Facts, Provenance};

    let parsed = SourceFile::parse("struct Data([u8; SIZE]);", Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let length = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| match super::lower(&node) {
            Some(super::Length::Expression(length)) => Some(length),
            _ => None,
        });
    assert!(length.is_some());
    if let Some(length) = length {
        assert!(length.check(&Facts::default()).is_none());
        for (constant, reports) in [
            (Constant::Integer(0), true),
            (Constant::Integer(1), false),
            (Constant::Unknown, false),
        ] {
            let facts = [Fact {
                ask: length.question(),
                provenance: Provenance::Source,
                answer: Answer::Constant(constant),
            }]
            .into_iter()
            .collect();
            assert_eq!(length.check(&facts).is_some(), reports);
        }
    }
}
