use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_only_a_direct_constant_borrow() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() { let _ = &VALUE; let _ = &local; }",
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let root = tree.syntax();
    let sites = root
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let first = sites.first().ok_or("missing first reference")?;
    assert_eq!(first.name, "VALUE");
    Ok(())
}

#[test]
fn skips_constants_selected_through_a_generic_type_parameter() {
    let parsed = SourceFile::parse(
        "fn f<T>() { let _ = &T::VALUE; let _ = &Owner::VALUE; }",
        Edition::CURRENT,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}
