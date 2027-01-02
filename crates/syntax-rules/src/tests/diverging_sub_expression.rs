use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn reports_visible_diverging_operands_only() {
    let parsed = SourceFile::parse(
        "fn f(value: bool) { value || return; value || true; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    assert_eq!(found.len(), 1);
}

#[test]
fn reports_single_break_in_labelled_break_values() {
    let parsed = SourceFile::parse(
        "fn f(value: bool) {\n\
            'outer: loop { 'inner: { break 'inner 'value: { break 'outer; }; } }\n\
            'local: { break 'local 'result: { break 'result; }; }\n\
            'plain: loop { break 'plain; }\n\
            'other: { break 'other 'many: { let _ = 1; break 'other; }; }\n\
        }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect();
    let texts = found
        .iter()
        .map(|candidate| {
            parsed
                .tree()
                .syntax()
                .text()
                .slice(candidate.range)
                .to_string()
        })
        .collect::<Vec<_>>();
    assert_eq!(texts, ["break 'outer", "break 'result"]);
}

#[test]
fn collects_only_direct_short_circuit_call_operands_for_never_evidence() {
    let parsed = SourceFile::parse(
        "fn f(b: bool) { b || stop(); b && value.stop(); b || { stop() }; b || (true == wrap(stop())); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    let facts: Facts = sites
        .iter()
        .map(super::Site::question)
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(sites.iter().all(|site| site.check(&facts).is_some()));
    assert!(
        sites
            .iter()
            .all(|site| site.check(&Facts::default()).is_none())
    );
}

#[test]
fn reports_only_never_typed_direct_panic_macro_arguments() {
    use whippy_evidence::Type;

    let parsed = SourceFile::parse(
        "fn consume(_: u8) {} fn other(_: &str) {}\n\
         fn a() { consume(panic!()); }\n\
         fn b() { other(panic!(\"stop\")); }\n\
         fn c() { consume(todo!()); }\n\
         fn d() { consume(1); }\n\
         fn e() { let _later = || Some(panic!()); } fn tail() -> Option<u8> { Some(panic!()) }\n\
         fn f() { consume(local::panic!()); }\n",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(
        sites
            .iter()
            .all(|site| site.question().want == whippy_evidence::Want::Type)
    );
    let facts: Facts = sites
        .iter()
        .map(super::Site::question)
        .map(|ask| Fact {
            ask,
            answer: Answer::Type(Type::Never),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(sites.iter().all(|site| site.check(&facts).is_some()));
    let non_never: Facts = sites
        .iter()
        .map(super::Site::question)
        .map(|ask| Fact {
            ask,
            answer: Answer::Type(Type::Other),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(sites.iter().all(|site| site.check(&non_never).is_none()));
}
