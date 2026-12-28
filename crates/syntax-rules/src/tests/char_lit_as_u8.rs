use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Type};

#[test]
fn asks_about_the_cast_result_and_preserves_outer_parentheses() {
    let tree = SourceFile::parse(
        r#"fn f() { let _ = ((('λ') as Alias), '\n' as u16, b'Q' as u8); }"#,
        Edition::Edition2024,
    )
    .tree();
    let casts = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Cast::lower(&node))
        .collect::<Vec<_>>();
    let [alias, wide] = casts.as_slice() else {
        assert_eq!(casts.len(), 2);
        return;
    };
    let facts: Facts = [
        Fact {
            ask: alias.ask(),
            provenance: whippy_evidence::Provenance::Source,
            answer: Answer::Type(Type::Integer("u8".to_owned())),
        },
        Fact {
            ask: wide.ask(),
            provenance: whippy_evidence::Provenance::Source,
            answer: Answer::Type(Type::Integer("u16".to_owned())),
        },
    ]
    .into_iter()
    .collect();
    let findings = casts
        .iter()
        .filter_map(|cast| cast.check(&facts))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(findings, ["(('λ') as Alias)"]);
    assert!(alias.check(&Facts::default()).is_none());
}
