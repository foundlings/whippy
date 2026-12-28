use super::Comparison;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Definition, Fact, Facts, Item, Provenance, Type, Want};

#[test]
fn lowers_only_strict_tolerance_bounds_and_requires_resolved_evidence() {
    let source = SourceFile::parse(
        "fn compare() {
            let _ = (a - b) < f32::EPSILON;
            let _ = f64::EPSILON > a - b;
            let _ = (a - b).abs() < f32::EPSILON;
            let _ = f32::EPSILON < a - b;
            let _ = a - b <= f32::EPSILON;
            let _ = a - b < custom::EPSILON;
        }",
        Edition::Edition2024,
    )
    .tree();
    let found = source
        .syntax()
        .descendants()
        .filter_map(|node| Comparison::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 3);

    for (index, site) in found.into_iter().enumerate() {
        assert!(site.check(&Facts::default()).is_none());
        let facts = site
            .asks()
            .into_iter()
            .map(|ask| Fact {
                ask,
                provenance: Provenance::Source,
                answer: if ask.want == Want::Definition {
                    Answer::Definition(Definition::Item(if index == 2 {
                        Item::Value
                    } else {
                        Item::PrimitiveFloatEpsilon
                    }))
                } else {
                    Answer::Type(Type::Float("f32".to_owned()))
                },
            })
            .collect();
        assert_eq!(site.check(&facts).is_some(), index != 2);
    }
}
