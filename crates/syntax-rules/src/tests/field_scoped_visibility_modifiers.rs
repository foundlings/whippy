use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_only_scoped_visibility_on_struct_fields() {
    let source = "mod allowed { pub mod scope { pub struct Named { pub(crate) crate_field: u8, pub(super) super_field: u8, pub(in crate::allowed) path_field: u8, pub public_field: u8, private_field: u8, pub(self) self_field: u8 } struct Tuple(pub(crate) u8, pub(in super) u8, pub u8, u8, pub(self) u8); enum E { Variant { field: u8 } } union U { field: u8 } mod inner { pub struct Local { pub(in self) field: u8 } pub mod child { pub struct Child { pub(in super) field: u8 } } } } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::check(&node))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "pub(crate)",
            "pub(super)",
            "pub(in crate::allowed)",
            "pub(crate)",
            "pub(in super)",
            "pub(in super)",
        ]
    );
}
