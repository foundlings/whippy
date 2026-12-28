use super::Comparison;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type};

#[test]
fn checks_integer_evidence_for_both_alternatives_and_reports_once() {
    let text = "fn f() { let _ = a - 1 >= b + 1; }";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Comparison::lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        assert_eq!(
            tree.syntax().text().slice(site.range).to_string(),
            "a - 1 >= b + 1"
        );
        let facts = |ty: &Type| {
            site.asks()
                .map(|ask| Fact {
                    ask,
                    answer: Answer::Type(ty.clone()),
                    provenance: Provenance::Source,
                })
                .collect::<Facts>()
        };
        let integer = Type::Integer("i32".to_owned());
        let custom = Type::Adt {
            origin: Origin::Local,
            path: "crate::Custom".to_owned(),
            arguments: vec![],
        };
        assert!(site.check(&facts(&integer)).is_some());
        assert!(site.check(&facts(&custom)).is_none());
        assert!(site.check(&Facts::default()).is_none());
    }
}

#[test]
fn grouped_steps_and_strict_comparisons_are_not_candidates() {
    let tree = SourceFile::parse(
        "fn f() { let _ = a >= (b + 1); let _ = a > b + 1; let _ = a <= b + -1; }",
        Edition::Edition2024,
    )
    .tree();
    assert!(
        !tree
            .syntax()
            .descendants()
            .any(|node| Comparison::lower(&node).is_some())
    );
}
