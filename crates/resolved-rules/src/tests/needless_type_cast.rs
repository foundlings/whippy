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
    let facts: Facts = sites
        .iter()
        .zip(["u8", "usize", "usize", "isize"])
        .map(|(site, name)| Fact {
            ask: site.target_question(),
            answer: Answer::Type(Type::Integer(name.to_owned())),
            provenance: Provenance::Source,
        })
        .collect();
    assert_eq!(
        sites
            .iter()
            .map(|site| site.check(&facts).is_some())
            .collect::<Vec<_>>(),
        [false, true, false, false]
    );
}

#[test]
fn supplies_second_edit_for_noncoercible_initializer() {
    let tree = SourceFile::parse(
        "fn byte() -> u8 { 3 } fn main() { let value: u8 = 12u8; let _ = value as i32; let _ = value as i32; let call: u8 = byte(); let _ = call as i32; let _ = call as i32; }",
        Edition::Edition2024,
    )
    .tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert_eq!(
        sites
            .first()
            .and_then(|site| site.initializer_edit("i32"))
            .map(|edit| edit.replacement),
        Some("12u8 as i32".to_owned())
    );
    assert_eq!(
        sites
            .get(1)
            .and_then(|site| site.initializer_edit("i32"))
            .map(|edit| edit.replacement),
        Some("byte() as i32".to_owned())
    );
}

#[test]
fn leaves_coercible_sum_initializer_unchanged() {
    let tree = SourceFile::parse(
        "fn main() { let value: u8 = 1 + 2; let _ = value as i32; let _ = value as i32; }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node));
    assert!(site.is_some());
    let Some(site) = site else { return };
    assert!(site.initializer_edit("i32").is_none());
}
