use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn recognizes_plain_nested_exit_blocks_and_rejects_other_control_flow() {
    let parsed = SourceFile::parse(
        r#"fn f(a: bool, b: bool) {
    if a { { return; } } else { work(); }
    loop {
        if a { { break; } } else { work(); }
        if a { { continue; } } else { work(); }
    }
    if a { { work(); } } else { work(); }
    if a { { 'target: { break 'target; } } } else { work(); }
    if a { { async { return; }; } } else { work(); }
    if a { { let exit = || { return; }; exit(); } } else { work(); }
    if a { { const { 1 }; } } else { work(); }
    if a { { try { 1 }; } } else { work(); }
    let _ = if a { { return; } } else { work(); };
    if a { if b { return; } else { inner(); } } else { work(); }
}"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::check(&branch))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            " else { work(); }",
            " else { work(); }",
            " else { work(); }",
            " else { inner(); }"
        ]
    );
}

#[test]
fn recognizes_written_panic_and_complete_exit_branches() {
    let parsed = SourceFile::parse(
        r#"fn work() {}
fn check(a: bool, b: bool, n: u8) {
    if a { panic!("direct"); } else { work(); }
    if a { { panic!("nested") } } else { work(); }
    if a { match n { 0 => return, _ => panic!("arm") } } else { work(); }
    if a { if b { panic!() } else { return; } } else { work(); }
    if a { panic!() } else if b { return; } else { work(); }
    if a { match n { 0 if b => return, _ => panic!() } } else { work(); }
    if a { match n { 0 => return, _ => work() } } else { work(); }
    let _ = if a { panic!() } else { 1 };
}
mod shadowed {
    macro_rules! panic { ($message:literal) => {{}} }
    fn check(a: bool) { if a { panic!("shadowed"); } else { super::work(); } }
}
"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let spans: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::check(&branch))
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            " else { work(); }",
            " else { work(); }",
            " else { work(); }",
            " else { work(); }",
            " else { return; }",
            " else { work(); }",
        ]
    );
}

#[test]
fn simple_statement_edit_only_covers_one_line_semicolon_statements() {
    let parsed = SourceFile::parse(
        r#"fn work() {}
fn check(flag: bool) {
    if flag { return; } else { work(); }
    if flag { return; } else { let value = 1; work(); }
    if flag { return; } else { work() }
    if flag { return; } else {
        work();
    }
}

"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let edits: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::simple_statement_edit(&branch))
        .collect();
    assert_eq!(edits.len(), 1);
    let edit = &edits[0];
    assert_eq!(edit.replacement, "    work();");
    assert_eq!(
        tree.syntax().text().slice(edit.range).to_string(),
        " else { work(); }"
    );
}

#[test]
fn typed_redundant_else_requires_divergence_evidence_for_each_branch() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        r#"struct S;
impl std::ops::Add for S { type Output = !; fn add(self, _: Self) -> ! { panic!() } }
impl std::ops::Not for S { type Output = !; fn not(self) -> ! { panic!() } }
impl std::ops::Deref for S { type Target = !; fn deref(&self) -> &! { panic!() } }
impl S { fn stop(self) -> ! { panic!() } fn halt(_: Self) -> ! { panic!() } fn keep(self) {} }
fn stop(_: S) -> ! { panic!() }
fn f(a: bool, b: bool) {
    if a { *S } else if b { !S; } else if a { return; } else if b { S + S }
    else if a { S.stop(); } else if b { stop(S) } else if a { S::halt(S) }
    else if b { S.keep(); } else { work() };
    if a { *S; } else if b { !S; } else { work() };
    if let Some(_) = Some(()) { return; } else { work() }
    if a { || stop(S) } else { work() }
    if a { macro_call!() } else { work() }
    if a { S + S } else { work() }
}
fn work() {}
"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let branches: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .collect();
    let first = branches.first().ok_or("first if expression is absent")?;
    let typed = super::Typed::lower(first).ok_or("typed chain did not lower")?;
    let questions: Vec<_> = typed.questions().collect();
    assert_eq!(questions.len(), 7);
    assert!(questions.iter().all(|ask| ask.want == Want::DivergingCall));
    let expected = [
        "*S",
        "!S",
        "S + S",
        "S.stop()",
        "stop(S)",
        "S::halt(S)",
        "S.keep()",
    ];
    assert_eq!(
        questions
            .iter()
            .map(|ask| {
                tree.syntax()
                    .text()
                    .slice(ask.span.start.into()..ask.span.end.into())
                    .to_string()
            })
            .collect::<Vec<_>>(),
        expected
    );
    assert!(typed.check(&Facts::default()).is_none());
    let partial: Facts = questions
        .iter()
        .take(questions.len() - 1)
        .copied()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(typed.check(&partial).is_none());
    let proven: Facts = questions
        .iter()
        .copied()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(typed.check(&proven).is_some());
    let rejected: Facts = questions
        .iter()
        .enumerate()
        .map(|(index, ask)| Fact {
            ask: *ask,
            answer: Answer::Holds(index != 2),
            provenance: Provenance::Source,
        })
        .collect();
    assert!(typed.check(&rejected).is_none());

    let lowered = branches
        .iter()
        .filter(|branch| {
            branch.syntax().parent().is_some_and(|parent| {
                ast::ExprStmt::can_cast(parent.kind()) || ast::StmtList::can_cast(parent.kind())
            })
        })
        .filter_map(super::Typed::lower)
        .count();
    assert_eq!(lowered, 3);
    Ok(())
}
