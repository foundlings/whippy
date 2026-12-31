use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, StandardTrait, Want};

#[test]
fn asks_for_standard_drop_on_free_function_generic_bounds() -> Result<(), &'static str> {
    let text = "fn inline<T: Drop>() {}\n\
        fn where_bound<T>() where T: core::ops::Drop {}\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    for site in sites {
        let ask = site.question();
        assert_eq!(ask.want, Want::StandardTrait(StandardTrait::Drop));
        let facts = Facts::from_iter([Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]);
        assert!(site.check(&facts).is_some());
        let start = usize::try_from(ask.span.start).map_err(|_| "invalid span")?;
        let end = usize::try_from(ask.span.end).map_err(|_| "invalid span")?;
        let path = text.get(start..end).ok_or("invalid source range")?;
        assert!(matches!(path, "Drop" | "core::ops::Drop"));
    }
    Ok(())
}

#[test]
fn excludes_opaque_return_bounds_and_other_items() {
    let text = "fn opaque() -> impl Drop { todo!() }\n\
        trait LocalDrop {}\n\
        fn local<T: LocalDrop>() {}\n\
        struct Value;\n\
        impl Drop for Value { fn drop(&mut self) {} }\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .all(|site| site.check(&Facts::default()).is_none())
    );
}
