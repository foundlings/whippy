use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};
use whippy_levels::Level;

const PARTIAL: &str = "struct Example { shown: u8, hidden: u8 } impl core::fmt::Debug for Example { fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { f.debug_struct(\"Example\").field(\"shown\", &self.shown).finish() } }";

#[test]
fn lowers_written_debug_impls_and_whole_impl_ranges() {
    let source = SourceFile::parse(PARTIAL, Edition::Edition2024).tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    let implementation_ranges = source
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .map(|implementation| implementation.syntax().text_range())
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert_eq!(implementation_ranges.len(), 1);
    for (site, range) in sites.iter().zip(implementation_ranges) {
        assert_eq!(site.range, range);
        assert_eq!(site.ask().want, Want::MissingDebugFields);
    }
    assert_eq!(super::LINT.default, Level::Allow);
}

#[test]
fn emits_only_a_confirmed_whole_impl_candidate() {
    let source = SourceFile::parse(PARTIAL, Edition::Edition2024).tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    for site in sites {
        let ask = site.ask();
        let facts: Facts = [Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]
        .into_iter()
        .collect();
        assert!(
            site.check(&facts)
                .is_some_and(|candidate| candidate.range == site.range)
        );
    }
}

#[test]
fn skips_non_impl_syntax() {
    let source = SourceFile::parse("struct Example { value: u8 }", Edition::Edition2024).tree();
    assert_eq!(
        source
            .syntax()
            .descendants()
            .filter_map(ast::Impl::cast)
            .filter_map(|implementation| super::Site::lower(implementation.syntax()))
            .count(),
        0
    );
}
