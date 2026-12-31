use crate::format_push_string::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, MacroOperand, Provenance, StringFact, Want};
use whippy_levels::Level;

const CONTROL: &str = r#"
fn main() {
    let mut string = String::new();
    string += &format!("{:?}", 1234);
    string.push_str(&format!("{:?}", 5678));
    macro_rules! string { () => { String::new() }; }
    string!().push_str(&format!("{:?}", 5678));
}
mod imports {
    mod a { fn f(string: &mut String) { use std::fmt::Write as _; string.push_str(&format!("{:?}", 1)); } }
    mod b { fn f(string: &mut String) { use std::fmt::Write; string.push_str(&format!("{:?}", 1)); } }
    mod c { use std::fmt::Write as _; fn f(string: &mut String) { string.push_str(&format!("{:?}", 1)); } }
    mod d { use std::fmt::Write; fn f(string: &mut String) { string.push_str(&format!("{:?}", 1)); } }
    mod e { fn a(string: &mut String) { use std::fmt::Write; string.push_str(&format!("{:?}", 1)); } fn b(string: &mut String) { use std::fmt::Write; string.push_str(&format!("{:?}", 1)); } }
    mod f { fn f(string: &mut String) { use std::fmt::Write as _; string.push_str(&format!("{:?}", 1)); } }
    mod g { fn f(string: &mut String) { use std::fmt::Write; string.push_str(&format!("{:?}", 1)); } }
    mod h { use std::fmt::Write as _; fn f(string: &mut String) { string.push_str(&format!("{:?}", 1)); } }
    mod i { use std::fmt::Write; fn f(string: &mut String) { string.push_str(&format!("{:?}", 1)); } }
    mod j { fn a(string: &mut String) { use std::fmt::Write; string.push_str(&format!("{:?}", 1)); } fn b(string: &mut String) { use std::fmt::Write; string.push_str(&format!("{:?}", 1)); } }
}
"#;

#[test]
fn pinned_driver_control_has_fifteen_candidate_sites() {
    assert_eq!(crate::format_push_string::LINT.default, Level::Allow);
    assert_eq!(
        crate::format_push_string::LINT.groups,
        &["clippy::pedantic"]
    );
    let source = SourceFile::parse(CONTROL, Edition::Edition2024).tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 15);
    for site in sites {
        assert!(
            site.questions()
                .any(|ask| ask.want == Want::MacroOperand(MacroOperand::StandardFormat))
        );
        assert!(site.questions().any(|ask| {
            matches!(
                ask.want,
                Want::StringFact(StringFact::OwnedString | StringFact::StringMethod)
            )
        }));
    }
}

#[test]
fn reports_only_when_the_receiver_is_a_string_and_macro_is_standard_format() {
    let source = SourceFile::parse(
        r#"fn f(out: &mut String) { out.push_str(&format!("{}", 1)); out += &format!("{}", 2); }"#,
        Edition::Edition2024,
    )
    .tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let Some(site) = sites.first() else {
        return;
    };
    let facts = Facts::from_iter(site.questions().map(|ask| Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }));
    assert!(site.check(&facts).is_some());
    let shadowed = Facts::from_iter(site.questions().map(|ask| Fact {
        ask,
        provenance: Provenance::Source,
        answer: if ask.want == Want::MacroOperand(MacroOperand::StandardFormat) {
            Answer::Holds(false)
        } else {
            Answer::Holds(true)
        },
    }));
    assert!(site.check(&shadowed).is_none());
}

#[test]
fn matches_original_control_spans_and_rejects_custom_and_shadowed_calls() {
    let source_text = r##"#![allow(dead_code)]
fn direct(out: &mut String, value: usize) { out.push_str(&format!("{value}")); }
fn append(mut out: String, value: usize) -> String {
    out += &format!("{value}");
    out.push_str(&(format!("{value}")));
    let saved = format!("{value}");
    out.push_str(&saved);
    out
}
struct Custom;
impl Custom { fn push_str(&mut self, _: &str) {} }
fn custom(out: &mut Custom, value: usize) { out.push_str(&format!("{value}")); }
fn shadowed(out: &mut String, value: usize) {
    macro_rules! format { ($value:expr) => { $value.to_string() }; }
    out.push_str(&format!(value));
}
"##;
    let source = SourceFile::parse(source_text, Edition::Edition2024).tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 5);
    let positive_spans = sites
        .iter()
        .take(3)
        .map(|site| {
            let start = usize::from(site.range.start());
            let end = usize::from(site.range.end());
            source_text.get(start..end)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        positive_spans,
        [
            Some("out.push_str(&format!(\"{value}\"))"),
            Some("out += &format!(\"{value}\")"),
            Some("out.push_str(&(format!(\"{value}\")))"),
        ]
    );
    let mut findings = 0;
    for (index, site) in sites.into_iter().enumerate() {
        let facts = Facts::from_iter(site.questions().map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: if (index == 3 && ask.want == Want::StringFact(StringFact::StringMethod))
                || (index == 4 && ask.want == Want::MacroOperand(MacroOperand::StandardFormat))
            {
                Answer::Holds(false)
            } else {
                Answer::Holds(true)
            },
        }));
        if site.check(&facts).is_some() {
            findings += 1;
        }
    }
    assert_eq!(findings, 3);
}
