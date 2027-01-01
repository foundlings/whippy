use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, ReceiverAdjustment};

fn sites(source: &str) -> Vec<super::super::iterator_steps::Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::ForExpr::cast)
        .filter_map(|expression| super::lower(&expression))
        .collect()
}

#[test]
fn direct_into_iter_loop_preserves_an_unadjusted_receiver() {
    let source = "fn run(mut owned: Vec<u8>, shared: &Vec<u8>, mutable: &mut Vec<u8>) { for _ in owned.into_iter() {} for _ in shared.into_iter() {} for _ in mutable.into_iter() {} }";
    let sites = sites(source);
    assert_eq!(sites.len(), 3);
    for (site, (adjustment, replacement)) in sites.iter().zip([
        (ReceiverAdjustment::None, "owned"),
        (ReceiverAdjustment::None, "shared"),
        (ReceiverAdjustment::None, "mutable"),
    ]) {
        let question = site.question();
        let facts = [Fact {
            ask: question,
            provenance: Provenance::Source,
            answer: Answer::ReceiverAdjustment(Some(adjustment)),
        }]
        .into_iter()
        .collect::<Facts>();
        let candidate = site.check(&facts);
        assert!(candidate.is_some());
        assert_eq!(
            site.source_edit(&facts)
                .map(|edit| edit.replacement.as_str()),
            Some(replacement)
        );
    }
}

#[test]
fn borrowed_trait_implementation_preserves_the_required_receiver_borrow() {
    let source = "struct Borrowed; impl IntoIterator for &Borrowed { type Item = (); type IntoIter = std::iter::Empty<()>; fn into_iter(self) -> Self::IntoIter { std::iter::empty() } } fn run(mut value: Borrowed) { for _ in value.into_iter() {} }";
    let lowered = sites(source);
    assert_eq!(lowered.len(), 1);
    for site in &lowered {
        let question = site.question();
        let facts = [Fact {
            ask: question,
            provenance: Provenance::Source,
            answer: Answer::ReceiverAdjustment(Some(ReceiverAdjustment::Borrow)),
        }]
        .into_iter()
        .collect::<Facts>();
        assert!(site.check(&facts).is_some());
        assert_eq!(
            site.source_edit(&facts)
                .map(|edit| edit.replacement.as_str()),
            Some("&value")
        );
    }
}

#[test]
fn lowers_direct_calls_but_rejects_chains_and_macro_receivers() {
    let source = r#"
struct Custom;
impl Custom { fn into_iter(self) {} }
macro_rules! source { () => { vec![1_u8] } }
fn run(value: Custom) {
    for _ in value.into_iter().map(|item| item) {}
    for _ in value.into_iter() {}
    for _ in source!().into_iter() {}
}
"#;
    let lowered = sites(source);
    assert_eq!(lowered.len(), 1);
    for site in &lowered {
        assert!(site.check(&Facts::default()).is_none());
    }
}

#[test]
fn lint_is_opt_in_via_pedantic() {
    assert_eq!(super::LINT.groups, &["clippy::pedantic"]);
    assert_eq!(super::LINT.default, whippy_levels::Level::Allow);
}
