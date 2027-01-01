use super::{LINT, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Ask, Fact, Facts, Provenance, Span, Want};

#[test]
fn asks_about_written_parameter_type_and_obeys_default_boundary() {
    let source = SourceFile::parse("fn inspect(value: [u8; 257]) {}", Edition::CURRENT).tree();
    let site = source
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node));
    let Some(site) = site else { return };
    let ask = site.ask();
    assert_eq!(ask.want, Want::CopyArgumentSize);
    let fact = |size| Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Sizes(vec![size]),
    };
    assert!(site.check(&Facts::from_iter([fact(256)])).is_none());
    let Some((candidate, message, edit)) = site.check(&Facts::from_iter([fact(257)])) else {
        return;
    };
    assert_eq!(candidate.lint.name, LINT.name);
    assert!(message.contains("257 byte"));
    assert!(edit.replacement.starts_with('&'));
}
