use ra_ap_syntax::{AstNode, Edition, SourceFile};
use super::{Declaration, Declared, enumerations, grown};

fn declarations(text: &str) -> Vec<Declaration> {
    SourceFile::parse(text, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Declaration::lower(&node))
        .collect()
}

#[test]
fn an_enum_is_reached_through_holders_and_renames_but_not_by_an_unrelated_type() {
    let changed = declarations("struct Payload([u8; 512]);");
    let held = declarations(
        "struct Wrapper(Vec<Payload>); \
         enum Through { A, B(Wrapper) } \
         enum Renamed { A, B { load: Load } } \
         enum Unrelated { A, B([u8; 4000]) }",
    );
    let renames = [("Payload".to_owned(), "Load".to_owned())];
    let changed = Declared {
        declarations: &changed,
        renames: &[],
    };
    let held = Declared {
        declarations: &held,
        renames: &renames,
    };
    let names = grown(&[changed], &[changed, held]);
    assert_eq!(
        names.iter().copied().collect::<Vec<_>>(),
        ["Payload", "Renamed", "Through", "Wrapper"]
    );
    assert_eq!(enumerations(held, &names).len(), 2);
}
