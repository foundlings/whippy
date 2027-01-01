use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Fact, Provenance};

fn site(expression: &str) -> Option<Site> {
    let source = SourceFile::parse(
        &format!("fn f(bytes: &[u8], bias: u8) {{ let _ = {expression}; }}"),
        Edition::Edition2024,
    );
    source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

#[test]
fn lowers_equality_filter_count_shapes_in_both_operand_orders() {
    for expression in [
        "bytes.iter().filter(|&&n| n == 5).count()",
        "bytes.iter().filter(|&n| *n == bias).count()",
        "bytes.iter().filter(|n| bias + 2 == **n).count()",
        "(&bytes[..]).iter().filter(|&n| *n == 5).count()",
    ] {
        assert!(site(expression).is_some(), "{expression}");
    }
}

#[test]
fn check_uses_worker_evidence_and_replaces_the_complete_call() -> Result<(), &'static str> {
    let expression = "(&bytes[..]).iter().filter(|&n| *n == 5).count()";
    let site = site(expression).ok_or("missing byte count")?;
    let facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    let report = site.check(&facts);
    assert!(report.is_some_and(|(candidate, edit)| {
        candidate.range == site.range
            && edit.range == site.range
            && edit.replacement == "bytecount::count((&bytes[..]), 5)"
    }));
    Ok(())
}

#[test]
fn rejects_non_equality_shapes_and_requires_worker_confirmation() {
    for expression in [
        "bytes.iter().filter(|&&n| n != 5).count()",
        "bytes.iter().filter(|&&n| n > 5).count()",
    ] {
        assert!(site(expression).is_none(), "{expression}");
    }
    for expression in [
        "bytes.iter().filter(|&&n| n == n + 1).count()",
        "bytes.iter().copied().filter(|&n| n == 5).count()",
    ] {
        assert!(
            site(expression).is_some_and(|site| {
                let facts = Facts::from_iter([Fact {
                    ask: site.ask(),
                    provenance: Provenance::Source,
                    answer: Answer::Holds(false),
                }]);
                site.check(&facts).is_none() && site.check(&Facts::default()).is_none()
            }),
            "{expression}"
        );
    }
}
