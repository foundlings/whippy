use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn reports_a_direct_local_supertrait_bound() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "trait Parent {} trait Child: Parent {} fn f() -> impl Child + Parent { todo!() }",
        Edition::CURRENT,
    );
    let root = parsed.tree().syntax().clone();
    let site = root
        .descendants()
        .find_map(|node| Site::lower(&node, &root))
        .ok_or("missing site")?;
    assert_eq!(site.check().lint.name, "clippy::implied_bounds_in_impls");
    assert_eq!(
        root.descendants()
            .filter_map(ast::ImplTraitType::cast)
            .count(),
        1
    );
    Ok(())
}
