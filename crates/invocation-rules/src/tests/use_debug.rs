use crate::{written_source, use_debug::LINT};
use whippy_evidence::{FormattingTrait, ImplementationCheck, Want};

fn checks(source: &str) -> Vec<crate::format_calls::Check> {
    written_source(source)
        .into_iter()
        .flat_map(|invocation| invocation.written)
        .flat_map(|written| written.checks)
        .filter(|check| check.lint.name == LINT.name)
        .collect()
}

#[test]
fn reports_each_debug_placeholder_with_the_full_placeholder_range() {
    let source = r#"println!("first {value:?}, second {value:#?}, hex {value:x?}");"#;
    let checks = checks(source);
    assert_eq!(checks.len(), 3);
    for text in ["{value:?}", "{value:#?}", "{value:x?}"] {
        let range = checks
            .iter()
            .find(|check| {
                let start: usize = check.range.start().into();
                let end: usize = check.range.end().into();
                source.get(start..end) == Some(text)
            })
            .map(|check| check.range);
        assert!(range.is_some());
    }
}

#[test]
fn ignores_escaped_braces_and_non_debug_formatting() {
    let checks = checks(r#"println!("{{:?}} {value} {value:x}");"#);
    assert!(checks.is_empty());
}

#[test]
fn asks_about_the_enclosing_debug_trait_implementation() -> Result<(), &'static str> {
    let source = r#"
        use std::fmt::{Debug, Formatter, Result};
        struct Record;
        impl Debug for Record {
            fn fmt(&self, f: &mut Formatter<'_>) -> Result {
                writeln!(f, "{self:?}")
            }
        }
    "#;
    let checks = checks(source);
    assert_eq!(checks.len(), 1);
    let expected =
        Want::TraitImplementation(ImplementationCheck::FormattingTrait(FormattingTrait::Debug));
    let evidence = checks.iter().find_map(|check| check.evidence);
    assert_eq!(evidence.map(|ask| ask.want), Some(expected));
    for check in checks {
        use whippy_evidence::{Answer, Fact, Facts, Provenance};
        assert!(check.finding(&Facts::default()).is_none());
        let ask = check.evidence.ok_or("expected trait check")?;
        for implements_debug in [true, false] {
            let facts = Facts::from_iter([Fact {
                ask,
                provenance: Provenance::Source,
                answer: Answer::Holds(implements_debug),
            }]);
            assert_eq!(check.finding(&facts).is_some(), !implements_debug);
        }
    }
    Ok(())
}

#[test]
fn ignores_format_macro() {
    assert!(checks(r#"fn f() { let _ = format!("{value:?}"); }"#).is_empty());
}
