use super::Access;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{
    Answer, Constant, Fact, Facts, IndexArgument, IndexedCollection, Indexing, Provenance,
};

#[test]
fn nearest_execution_boundary_controls_constant_indexes() {
    let source = r#"
        const A: u8 = values[0];
        static B: u8 = values[1];
        const fn read() -> u8 {
            let nested = || values[2];
            fn runtime() -> u8 { values[3] }
            values[4]
        }
        fn read_again() {
            let _ = [values[5]; lengths[6]];
            let _ = const { values[7] };
            let _ = values[8];
        }
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let decisions: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Access::lower(&node))
        .map(|access| access.in_constant_context())
        .collect();
    assert_eq!(
        decisions,
        [true, true, false, false, true, false, true, true, false]
    );
}

#[test]
fn reports_only_direct_string_key_indexing_on_semantically_confirmed_map_parameters()
-> Result<(), String> {
    let source =
        "fn lookup(map: std::collections::HashMap<String, usize>) { let _ = map[\"key\"]; }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let access = tree
        .syntax()
        .descendants()
        .find_map(|node| Access::lower(&node))
        .ok_or_else(|| "map index site was missed".to_owned())?;
    let facts = [Fact {
        ask: access.ask(),
        provenance: Provenance::Source,
        answer: Answer::Indexing(Some(Indexing {
            collection: IndexedCollection::HashMapStringUsizeParameter,
            argument: IndexArgument::Element(Constant::Runtime),
        })),
    }]
    .into_iter()
    .collect::<Facts>();
    let finding = access
        .check(&facts)
        .ok_or_else(|| "map key index was missed".to_owned())?;
    assert_eq!(finding.message, "indexing may panic");
    Ok(())
}

#[test]
fn map_keys_require_a_string_literal_and_worker_evidence() {
    let source = r##"fn lookup(map: M, r#type: &str) {
        let _ = map[r#"raw"#];
        let _ = map[r#type];
        let _ = map["key".trim()];
        let _ = (*map)["notices"];
        let _ = (*map)[r#type];
    }"##;
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let results: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Access::lower(&node))
        .map(|access| {
            assert!(access.check(&Facts::default()).is_none());
            let facts = [Fact {
                ask: access.ask(),
                provenance: Provenance::Source,
                answer: Answer::Indexing(Some(Indexing {
                    collection: IndexedCollection::HashMapStringUsizeParameter,
                    argument: IndexArgument::Element(Constant::Runtime),
                })),
            }]
            .into_iter()
            .collect();
            access.check(&facts).is_some()
        })
        .collect();
    assert_eq!(results, [true, false, false, true, false]);
}
