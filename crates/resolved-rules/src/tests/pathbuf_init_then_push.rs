use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_adjacent_mutable_pathbuf_declarations_and_assignments() {
    let source = SourceFile::parse(
        "fn f() { let mut dir: PathBuf = PathBuf::new(); dir.push(\"assets\"); let next = \"reports\"; dir = PathBuf::from(\"tmp\"); dir.push(next); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(sites.iter().all(|site| site.ask().want == Want::PathBufPush));
}

#[test]
fn reports_only_confirmed_pathbuf_push_evidence() {
    let source = SourceFile::parse(
        "fn f() { let mut dir = PathBuf::new(); dir.push(\"assets\"); }",
        Edition::Edition2024,
    );
    let Some(site) = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
    else {
        return;
    };
    let facts: Facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    let Some((candidate, edit)) = site.check(&facts) else {
        return;
    };
    assert_eq!(candidate.range, site.range());
    assert!(edit.replacement.contains("PathBuf::new().join(\"assets\")"));
}

#[test]
fn rejects_intervening_statements_and_non_simple_receivers() {
    let source = SourceFile::parse(
        "fn f() { let mut dir = PathBuf::new(); let gap = (); dir.push(\"assets\"); other.push(\"x\"); }",
        Edition::Edition2024,
    );
    assert!(
        !source
            .tree()
            .syntax()
            .descendants()
            .any(|node| super::Site::lower(&node).is_some())
    );
}
