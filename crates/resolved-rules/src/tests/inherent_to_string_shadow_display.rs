use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_display_evidence_for_the_shadow_diagnostic() {
    let source = SourceFile::parse(
        "struct Item; impl Item { fn to_string(&self) -> String { String::new() } }",
        Edition::Edition2024,
    )
    .tree();
    let site = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .find_map(|implementation| {
            implementation
                .assoc_item_list()?
                .assoc_items()
                .find_map(|item| match item {
                    ast::AssocItem::Fn(method) => super::lower(&implementation, &method),
                    ast::AssocItem::Const(_)
                    | ast::AssocItem::MacroCall(_)
                    | ast::AssocItem::TypeAlias(_) => None,
                })
        });
    assert!(site.is_some());
    let Some(site) = site else { return };
    let display = Facts::from_iter([Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]);
    assert_eq!(
        site.check(&display)
            .map(|finding| finding.candidate.lint.name),
        Some(super::LINT.name)
    );
    let no_display = Facts::from_iter([Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(false),
    }]);
    assert!(site.check(&no_display).is_none());
}
