use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, StandardTrait, Want};

#[test]
fn asks_for_standard_drop_in_borrowed_and_boxed_objects() -> Result<(), &'static str> {
    let text = "fn borrowed(value: &dyn Drop) {}\n\
        type Boxed = Box<dyn std::ops::Drop + Send>;\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    for site in sites {
        let asks = site.asks();
        assert!(
            asks.iter()
                .any(|ask| { ask.want == Want::StandardTrait(StandardTrait::Drop) })
        );
        let facts = asks
            .into_iter()
            .map(|ask| Fact {
                answer: if ask.want == Want::StandardTrait(StandardTrait::Drop) {
                    Answer::Holds(true)
                } else {
                    Answer::Listed(Some("boxed::Box".to_owned()))
                },
                provenance: Provenance::Source,
                ask,
            })
            .collect::<Facts>();
        let Some(candidate) = site.check(&facts) else {
            return Err("standard Drop object should be reported");
        };
        let range = crate::span(candidate.range);
        let start = usize::try_from(range.start).map_err(|_| "invalid span")?;
        let end = usize::try_from(range.end).map_err(|_| "invalid span")?;
        let path = text.get(start..end).ok_or("invalid source range")?;
        assert!(matches!(path, "Drop" | "std::ops::Drop"));
    }
    Ok(())
}

#[test]
fn rejects_local_drop_and_non_box_alias_evidence() {
    let text = "trait Drop {}\n\
        fn local(value: &dyn Drop) {}\n\
        type Boxed = Box<dyn Send>;\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .all(|site| site.check(&Facts::default()).is_none())
    );
}
