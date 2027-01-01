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
        .find_map(|node| super::Site::lower(&node));
    assert!(site.is_some());
    let Some(site) = site else { return };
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

#[test]
fn rejects_out_of_range_literals_and_accepts_pointer_integer_targets_when_portable() {
    let tree = SourceFile::parse(
        "fn main() { let value: u16 = 300; let _ = value as u8; let other: u8 = 1; let _ = other as usize; let too_large: u32 = 65536; let _ = too_large as usize; let negative: i32 = -32769; let _ = negative as isize; }",
        Edition::Edition2024,
    )
    .tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
    let facts: Facts = [
        Fact {
            ask: sites[0].target_question(),
            answer: Answer::Type(Type::Integer("u8".to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: sites[1].target_question(),
            answer: Answer::Type(Type::Integer("usize".to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: sites[2].target_question(),
            answer: Answer::Type(Type::Integer("usize".to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: sites[3].target_question(),
            answer: Answer::Type(Type::Integer("isize".to_owned())),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    assert!(sites[0].check(&facts).is_none());
    assert!(sites[1].check(&facts).is_some());
    assert!(sites[2].check(&facts).is_none());
    assert!(sites[3].check(&facts).is_none());
}
