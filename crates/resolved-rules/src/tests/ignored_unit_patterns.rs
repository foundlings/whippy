use super::{LINT, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_only_untyped_wildcard_lets_and_peels_borrows() -> Result<(), &'static str> {
    let source = "fn work() {} fn f() { let _ = (); let _ = work(); let _ = &(); let _: () = work(); let _ = 7; } fn g(_: ()) {}";
    let found = sites(source);
    if found.len() != 4 {
        return Err("expected unit-shaped untyped wildcard lets only");
    }
    let borrowed = found.get(2).ok_or("borrowed initializer site missing")?;
    let ask = borrowed.ask();
    if ask.want != Want::Unit {
        return Err("initializer must request unit evidence");
    }
    let start = usize::try_from(ask.span.start).map_err(|_| "invalid span")?;
    let end = usize::try_from(ask.span.end).map_err(|_| "invalid span")?;
    if source.get(start..end) != Some("()") {
        return Err("explicit borrow was not peeled for evidence");
    }
    let facts = Facts::from_iter([Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]);
    let (_, edit) = borrowed
        .check(&facts)
        .ok_or("borrowed unit evidence should report")?;
    if edit.replacement != "&()" {
        return Err("borrowed unit pattern must preserve the reference type");
    }
    Ok(())
}

#[test]
fn emits_wildcard_replacement_only_with_positive_unit_evidence() -> Result<(), &'static str> {
    let source = "fn work() {} fn f() { let _ = work(); }";
    let found = sites(source);
    let site = found.first().ok_or("wildcard let site missing")?;
    if site.check(&Facts::default()).is_some() {
        return Err("missing evidence must stay quiet");
    }
    let ask = site.ask();
    let facts = Facts::from_iter([Fact {
        ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]);
    let (candidate, edit) = site.check(&facts).ok_or("unit evidence should report")?;
    if candidate.lint.name != LINT.name || edit.replacement != "()" {
        return Err("candidate or machine edit differs");
    }
    let start = usize::from(edit.range.start());
    let end = usize::from(edit.range.end());
    if source.get(start..end) != Some("_") {
        return Err("edit must replace only the wildcard");
    }
    let negative = Facts::from_iter([Fact {
        ask,
        answer: Answer::Holds(false),
        provenance: Provenance::Source,
    }]);
    if site.check(&negative).is_some() {
        return Err("negative evidence must stay quiet");
    }
    Ok(())
}

#[test]
fn accepts_parenthesized_explicit_borrow_shape() -> Result<(), &'static str> {
    let found = sites("fn f() { let _ = (&(())); }");
    let site = found.first().ok_or("parenthesized borrow site missing")?;
    let ask = site.ask();
    let start = usize::try_from(ask.span.start).map_err(|_| "invalid span")?;
    let end = usize::try_from(ask.span.end).map_err(|_| "invalid span")?;
    if "fn f() { let _ = (&(())); }".get(start..end) != Some("()") {
        return Err("parentheses and borrow should be peeled");
    }
    Ok(())
}
