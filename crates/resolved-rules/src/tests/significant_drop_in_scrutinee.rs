use ra_ap_syntax::{AstNode as _, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Want};

#[test]
fn finds_direct_tuple_and_comparison_match_operands() {
    let parsed = SourceFile::parse(
        "fn f() { match m.lock().unwrap().len() { _ => {} } match (m.lock().unwrap().len(), 1) { _ => {} } match m.lock().unwrap().len() == 1 { _ => {} } }",
        Edition::Edition2021,
    );
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    assert!(
        sites
            .iter()
            .all(|site| site.expression == "m.lock().unwrap().len()")
    );
}

#[test]
fn lowers_guard_field_assignments_with_clippy_primary_spans() {
    let parsed = SourceFile::parse(
        "fn f() {\n    match lock.lock().unwrap().id = n { _ => {} }\n    match n = lock.lock().unwrap().id { _ => {} }\n    match lock.lock().unwrap().id += 1 { _ => {} }\n    match n += lock.lock().unwrap().id { _ => {} }\n}",
        Edition::Edition2021,
    );
    let source = parsed.tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
    let primaries = sites
        .iter()
        .map(|site| source.syntax().text().slice(site.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        primaries,
        [
            "lock.lock().unwrap().id = n",
            "lock.lock().unwrap().id",
            "lock.lock().unwrap().id += 1",
            "lock.lock().unwrap().id",
        ]
    );
    assert_eq!(
        sites
            .iter()
            .map(|site| site.replacement)
            .collect::<Vec<_>>(),
        ["()", "value", "()", "value"]
    );
    assert_eq!(
        sites
            .iter()
            .map(|site| site.expression.as_str())
            .collect::<Vec<_>>(),
        [
            "lock.lock().unwrap().id = n",
            "lock.lock().unwrap().id",
            "lock.lock().unwrap().id += 1",
            "lock.lock().unwrap().id",
        ]
    );
}

#[test]
fn lowers_if_let_and_while_let_guard_conditions_and_dereferenced_match() {
    let parsed = SourceFile::parse(
        r#"async fn f(lock: &std::sync::Mutex<Vec<i32>>, number: &std::sync::Mutex<i32>) {
            if let Some(n) = lock.lock().unwrap().first().copied() { consume(n); }
            while let Some(n) = lock.lock().unwrap().pop() { consume(n); }
            match *fetch(number).await.unwrap() { _ => {} }
            if let Some(n) = lock.lock().unwrap().first() { consume(*n); }
            if let Some(n) = lock.lock().unwrap().first().copied() && n > 0 { consume(n); }
            while let Some(n) = lock.lock().unwrap().pop().filter(|n| *n > 0) { consume(n); }
        }"#,
        Edition::Edition2021,
    );
    let source = parsed.tree();
    let sites = source
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    let primaries = sites
        .iter()
        .map(|site| source.syntax().text().slice(site.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(
        primaries,
        [
            "lock.lock().unwrap().first().copied()",
            "lock.lock().unwrap().pop()",
            "*fetch(number).await.unwrap()",
        ]
    );
    assert!(
        sites
            .iter()
            .all(|site| site.ask().want == Want::GuardScalar)
    );
    assert!(
        sites
            .iter()
            .find(|site| site.expression.ends_with(".pop()"))
            .is_some_and(|while_site| {
                let facts = Facts::from_iter([Fact {
                    ask: while_site.ask(),
                    provenance: whippy_evidence::Provenance::Source,
                    answer: Answer::Holds(true),
                }]);
                while_site
                    .check(&facts)
                    .is_some_and(|(_, edits)| edits.is_empty())
            })
    );
}
