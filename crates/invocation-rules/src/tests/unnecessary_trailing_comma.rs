use crate::{Target, direct, written};
use whippy_clippy_config::settings::Settings;
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Provenance};

fn candidates(source: &str, origin: Origin, path: &str) -> Vec<whippy_candidate::Candidate> {
    let Some(invocation) = written(source) else {
        return Vec::new();
    };
    let ask = invocation.ask(false);
    let facts = [Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Definition(Definition::Macro {
            origin,
            path: path.to_owned(),
            listed: None,
        }),
    }]
    .into_iter()
    .collect::<Facts>();
    direct(&invocation, &facts, &Settings::default(), Target::Normal)
        .into_iter()
        .filter(|candidate| candidate.lint.name == crate::unnecessary_trailing_comma::LINT.name)
        .collect()
}

#[test]
fn matches_resolved_standard_println_and_preserves_clippy_span() {
    let source = "println!(\"value\"  ,  )";
    let findings = candidates(source, Origin::Builtin, "std::println");
    assert_eq!(findings.len(), 1);
    let reported = findings.first().and_then(|finding| {
        source.get(usize::from(finding.range.start())..usize::from(finding.range.end()))
    });
    assert_eq!(reported, Some("  ,  "));
}

#[test]
fn permits_earlier_line_breaks_and_qualified_standard_path() {
    assert_eq!(
        candidates(
            "println!(\n    \"value\",\n    1,)",
            Origin::Builtin,
            "std::println",
        )
        .len(),
        1
    );
    assert_eq!(
        candidates("std::println!(\"value\",)", Origin::Builtin, "std::println").len(),
        1
    );
}

#[test]
fn rejects_nonstandard_and_nonadjacent_comma_shapes() {
    for source in [
        "println!(\"value\")",
        "println!(\"value\", /* comment */)",
        "println!(\"value\"\n,)",
        "println!(\"value\",\n)",
    ] {
        assert!(candidates(source, Origin::Builtin, "std::println").is_empty());
    }
    assert!(candidates("println!(\"value\",)", Origin::Local, "crate::println").is_empty());
}

#[test]
fn recognizes_builtin_definition_path_but_not_a_dependency_with_the_same_name() {
    let source = r#"println!(concat!("a", "b"),)"#;
    assert_eq!(
        candidates(source, Origin::Builtin, "std::macros::println").len(),
        1
    );
    assert!(candidates(source, Origin::Dependency, "std::macros::println").is_empty());
    assert!(candidates(source, Origin::Builtin, "std::macros::eprintln").is_empty());
}
