use super::{LINT, Site};
use ra_ap_syntax::{AstNode, SourceFile};
use whippy_evidence::{Answer, Ask, Fact, Facts, Provenance, Span, StandardItem, Want};

fn sites(source: &str) -> Vec<Site> {
    let file = SourceFile::parse(source, ra_ap_syntax::Edition::CURRENT);
    file.tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn targets_qualified_calls_outside_main_and_asks_for_builtin_identity() {
    let source = "fn stop() { std::process::exit(4); } fn main() { std::process::exit(0); }";
    let found = sites(source);
    assert_eq!(found.len(), 1);
    let Some(site) = found.first() else {
        return;
    };
    let (range, lint) = site.target();
    assert_eq!(lint.name, LINT.name);
    let start = usize::from(range.start());
    let end = usize::from(range.end());
    assert_eq!(source.get(start..end), Some("std::process::exit(4)"));
    assert_eq!(
        site.questions().next(),
        Some(Ask {
            span: Span {
                start: u32::from(range.start()),
                end: u32::from(range.end()),
            },
            want: Want::StandardItem(StandardItem::ProcessExit),
        })
    );
}

#[test]
fn rejects_lookalikes_and_calls_without_one_argument() {
    let found = sites(
        "fn f() { process::exit(1); std::process::exit(); std::process::exit(1, 2); } mod process { pub fn exit(_: i32) {} }",
    );
    assert!(found.is_empty());
}

#[test]
fn skips_associated_functions_like_the_driver() {
    let found = sites(
        "struct Service; impl Service { fn main() { std::process::exit(4); } fn quit() { std::process::exit(5); } }",
    );
    assert!(found.is_empty());
}

#[test]
fn requires_positive_standard_item_evidence() {
    let source = "fn stop() { std::process::exit(4); }";
    let found = sites(source);
    assert_eq!(found.len(), 1);
    let Some(site) = found.first() else {
        return;
    };
    let (range, _) = site.target();
    let ask = Ask {
        span: Span {
            start: u32::from(range.start()),
            end: u32::from(range.end()),
        },
        want: Want::StandardItem(StandardItem::ProcessExit),
    };
    let facts = Facts::from_iter([Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]);
    assert_eq!(
        site.check(&facts).map(|candidate| (
            candidate.lint.name,
            candidate.range,
            candidate.message
        )),
        Some((LINT.name, range, "usage of `process::exit`")),
    );
    let shadowed = Facts::from_iter([Fact {
        ask,
        provenance: Provenance::Source,
        answer: Answer::Holds(false),
    }]);
    assert!(site.check(&shadowed).is_none());
    assert!(site.check(&Facts::default()).is_none());
}
