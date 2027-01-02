use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str, edition_2024: bool, stmt_expr_attributes: bool) -> Vec<super::Site> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    tree.syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node, edition_2024, stmt_expr_attributes))
        .collect()
}

fn facts_for(asks: Vec<whippy_evidence::Ask>, answer: bool) -> Facts {
    asks.into_iter()
        .map(|ask| Fact {
            ask,
            answer: Answer::Holds(answer),
            provenance: Provenance::Source,
        })
        .collect()
}

#[test]
fn unit_if_statement_asks_for_expression_and_tail_block() -> Result<(), &'static str> {
    let found = sites(
        "fn f(flag: bool) { if flag { () } else { () }; }",
        true,
        false,
    );
    let [site] = found.as_slice() else {
        return Err("expected one if statement");
    };
    let asks = site.asks();
    if asks.len() != 2 || asks.iter().any(|ask| ask.want != Want::Unit) {
        return Err("expected unit evidence for expression and enclosing block");
    }
    assert!(site.check(&Facts::default()).is_none());
    assert!(site.check(&facts_for(asks, true)).is_some());
    Ok(())
}

#[test]
fn nonunit_or_diverging_expression_is_rejected() -> Result<(), &'static str> {
    let found = sites(
        "fn f(flag: bool) { if flag { 1 } else { 2 }; }",
        true,
        false,
    );
    let [site] = found.as_slice() else {
        return Err("expected one if statement");
    };
    assert!(site.check(&facts_for(site.asks(), false)).is_none());
    Ok(())
}

#[test]
fn match_statement_is_supported_and_attribute_gate_is_respected() -> Result<(), &'static str> {
    let found = sites(
        "fn f(value: bool) { match value { true => (), false => () }; }",
        true,
        false,
    );
    let [site] = found.as_slice() else {
        return Err("expected one match statement");
    };
    assert_eq!(site.range.len(), 1.into());

    let attributed = "fn f(flag: bool) { #[allow(unused)] if flag { () } else { () }; }";
    assert!(sites(attributed, true, false).is_empty());
    assert_eq!(sites(attributed, true, true).len(), 1);
    Ok(())
}

#[test]
fn pre_2024_tail_is_uncertain_but_non_tail_is_accepted() {
    assert!(
        sites(
            "fn f(flag: bool) { if flag { () } else { () }; }",
            false,
            false
        )
        .is_empty()
    );
    assert_eq!(
        sites(
            "fn f(flag: bool) { if flag { () } else { () }; consume(); }",
            false,
            false
        )
        .len(),
        1
    );
}
