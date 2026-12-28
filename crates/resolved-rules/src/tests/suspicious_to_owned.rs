use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, CloneEffect, Fact, Facts, Provenance};

#[test]
fn specific_and_general_rules_share_one_question_and_never_fire_together() {
    let parsed = SourceFile::parse(
        "fn f() { value.to_owned(); value.to_owned(1); value.into_owned(); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let source = parsed.tree();
    let candidates = source
        .syntax()
        .descendants()
        .filter_map(|node| Some((super::lower(&node)?, crate::implicit_clone::lower(&node)?)))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
    for (cow, ordinary) in candidates {
        assert_eq!(cow.question(), ordinary.question());
        assert_eq!(
            source.syntax().text().slice(cow.range).to_string(),
            "value.to_owned()"
        );
        for (kind, specific, general) in [
            (CloneEffect::Neither, false, false),
            (CloneEffect::ClonesCow, true, false),
            (CloneEffect::ImplicitClone, false, true),
        ] {
            let facts: Facts = [Fact {
                ask: cow.question(),
                provenance: Provenance::Source,
                answer: Answer::CloneEffect(kind),
            }]
            .into_iter()
            .collect();
            assert_eq!(cow.check(&facts).is_some(), specific);
            assert_eq!(ordinary.check(&facts).is_some(), general);
        }
    }
}
