use crate::format_push_string::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, MacroOperand, Provenance, StringFact, Want};

const CONTROL: &str = include_str!("/Users/laragana/workspace/whippy/scratch/astra/prefix382/batch/clippy-breadth-next/format_push_string.rs");

#[test]
fn pinned_driver_control_has_fifteen_candidate_sites() {
    let source = SourceFile::parse(CONTROL, Edition::Edition2024).tree();
    let sites = source.syntax().descendants().filter_map(|node| lower(&node)).collect::<Vec<_>>();
    assert_eq!(sites.len(), 15);
    for site in sites {
        assert!(site.questions().any(|ask| ask.want == Want::MacroOperand(MacroOperand::StandardFormat)));
        assert!(site.questions().any(|ask| ask.want == Want::StringFact(StringFact::OwnedString)));
    }
}

#[test]
fn reports_only_when_the_receiver_is_a_string_and_macro_is_standard_format() {
    let source = SourceFile::parse(
        r#"fn f(out: &mut String) { out.push_str(&format!("{}", 1)); out += &format!("{}", 2); }"#,
        Edition::Edition2024,
    ).tree();
    let sites = source.syntax().descendants().filter_map(|node| lower(&node)).collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let Some(site) = sites.first() else { return; };
    let facts = Facts::from_iter(site.questions().map(|ask| Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }));
    assert!(site.check(&facts).is_some());
    let shadowed = Facts::from_iter(site.questions().map(|ask| Fact {
        ask,
        provenance: Provenance::Source,
        answer: if ask.want == Want::MacroOperand(MacroOperand::StandardFormat) { Answer::Holds(false) } else { Answer::Holds(true) },
    }));
    assert!(site.check(&shadowed).is_none());
}
