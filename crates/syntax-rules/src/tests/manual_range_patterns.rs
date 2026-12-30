use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn accepts_connected_integer_alternatives_without_crossing_gaps() {
    let source = SourceFile::parse(
        "fn f(n: i32) { match n {
         -1 | -3 | -2 => (), 0 | 1 => (), (3..5) | 6 => (),
         8 | 9..=10 => (), 15..20 | 17..=21 | 22 => (),
         23..=25 | 27 => (), _ => () } }",
        Edition::Edition2024,
    );
    let file = source.tree();
    let spans: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|site| file.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(
        spans,
        ["-1 | -3 | -2", "8 | 9..=10", "15..20 | 17..=21 | 22"]
    );
}

#[test]
fn macro_candidates_require_the_selected_written_bang() -> Result<(), &'static str> {
    use whippy_evidence::{Answer, Fact, Facts, Provenance};
    let parsed = SourceFile::parse(
        r#"
        macro_rules! wrap {
            (a) => { matches!(3, 1 | 2 | 3) };
            (b) => { matches!(5, 4 | 5 | 6) };
        }
        fn run() {
            let _ = wrap!(b);
            let _ = matches!((3, 1).0, -1 | 0 | 1 if true,);
            let _ = matches!(5, 1 | 2 | 5);
        }
        "#,
        Edition::Edition2024,
    );
    let file = parsed.tree();
    let mut patterns = super::MacroPatterns::default();
    for node in file.syntax().descendants() {
        patterns.collect(&node, Edition::Edition2024);
    }
    let sites = patterns.finish(file.syntax());
    let [direct, unused, selected] = sites.as_slice() else {
        return Err("expected one written call and two template candidates");
    };
    assert_eq!(unused.question(), selected.question());
    let facts = [direct, selected]
        .into_iter()
        .map(|site| Fact {
            ask: site.question(),
            answer: Answer::Spans(vec![site.bang]),
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    assert!(unused.check(&facts).is_none());
    assert!(direct.check(&Facts::default()).is_none());
    let spans: Vec<_> = sites
        .iter()
        .filter_map(|site| site.check(&facts))
        .map(|hit| file.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(spans, ["-1 | 0 | 1", "4 | 5 | 6"]);
    Ok(())
}

#[test]
fn separates_turbofish_commas_from_patterns_and_guards() {
    let parsed = SourceFile::parse(
        r#"fn run() {
            let _ = matches!(value::<u8, i16>(), 3 | 4 | 5 if check::<u8, i16>(),);
            let _ = matches!(value::<u8, i16>(), 3 | 4 | 6);
            let _ = matches!(value::<u8, i16>(), 1 | 2 | 3,);
        }"#,
        Edition::Edition2024,
    );
    let file = parsed.tree();
    let mut patterns = super::MacroPatterns::default();
    for node in file.syntax().descendants() {
        patterns.collect(&node, Edition::Edition2024);
    }
    let spans: Vec<_> = patterns
        .finish(file.syntax())
        .iter()
        .map(|site| file.syntax().text().slice(site.pattern).to_string())
        .collect();
    assert_eq!(spans, ["3 | 4 | 5", "1 | 2 | 3"]);
}
