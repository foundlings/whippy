use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, StandardItem, Want};

fn evidence(method: bool, unit: bool) -> Result<Facts, &'static str> {
    let tree = SourceFile::parse(
        "fn f(values: &[u8]) { values.is_sorted_by_key(|value| { *value; }); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("standard sorted-key closure missing")?;
    Ok(site
        .asks()
        .into_iter()
        .enumerate()
        .filter_map(|(index, ask)| {
            let holds = if index == 0 { method } else { unit };
            holds.then_some(Fact {
                ask,
                answer: Answer::Holds(true),
                provenance: Provenance::Source,
            })
        })
        .collect())
}

#[test]
fn requires_standard_slice_method_and_unit_closure_result() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f(values: &[u8]) { values.is_sorted_by_key(|value| { *value; }); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("standard sorted-key closure missing")?;
    let asks = site.asks();
    let [method, output] = asks.as_slice() else {
        return Err("standard sorted-key asks missing");
    };
    assert_eq!(
        method.want,
        Want::StandardItem(StandardItem::SliceIsSortedByKey)
    );
    assert_eq!(output.want, Want::Unit);
    assert!(site.check(&Facts::default()).is_none());
    assert!(site.check(&evidence(false, true)?).is_none());
    assert!(site.check(&evidence(true, false)?).is_none());
    assert!(site.check(&evidence(true, true)?).is_some());
    Ok(())
}

#[test]
fn custom_method_requires_negative_standard_method_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "struct Rows; impl Rows { fn is_sorted_by_key(&self, _: impl Fn(&u8) -> ()) -> bool { true } } fn f(rows: &Rows) { rows.is_sorted_by_key(|_| ()); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("custom sorted-key closure missing")?;
    let asks = site.asks();
    let [method, output] = asks.as_slice() else {
        return Err("custom sorted-key asks missing");
    };
    let evidence = [
        Fact {
            ask: *method,
            answer: Answer::Holds(false),
            provenance: Provenance::Source,
        },
        Fact {
            ask: *output,
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    assert!(site.check(&evidence).is_none());
    Ok(())
}

#[test]
fn preserves_existing_sort_by_key_unit_check() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f(values: &mut [u8]) { values.sort_by_key(|_| { () }); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("sort-by-key closure missing")?;
    let asks = site.asks();
    let [ask] = asks.as_slice() else {
        return Err("sort-by-key should request only closure result evidence");
    };
    assert_eq!(ask.want, Want::Unit);
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask: *ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}

#[test]
fn sort_key_closure_requires_unit_evidence() -> Result<(), &'static str> {
    let tree = SourceFile::parse(
        "fn f() { values.sort_by_key(|_| side_effect()); values.sort(); }",
        Edition::Edition2024,
    )
    .tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("sort key closure missing")?;
    let asks = site.asks();
    let [ask] = asks.as_slice() else {
        return Err("one key result required");
    };
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask: *ask,
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_some());
    Ok(())
}
