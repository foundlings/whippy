use super::check;
use crate::unnecessary_rest_pattern::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, RecordFields};

fn facts(site: &Site, answer: RecordFields) -> Facts {
    Facts::from_iter([Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::RecordFields(answer),
    }])
}

#[test]
fn replaces_rest_in_declared_order() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "struct Data { z: i32, a: i32 } fn f(d: Data) { let Data { .. } = d; }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("record pattern")?;
    let (_, edit) = check(
        &site,
        &facts(&site, RecordFields::Missing(vec!["z".into(), "a".into()])),
    )
    .ok_or("finding")?;
    assert_eq!(edit.replacement, "z: _, a: _");
    Ok(())
}

#[test]
fn inserts_before_retained_rest() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "struct Data { z: i32, hidden: i32 } fn f(d: Data) { let Data { .. } = d; }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("record pattern")?;
    let (_, edit) = check(
        &site,
        &facts(&site, RecordFields::MissingWithRest(vec!["z".into()])),
    )
    .ok_or("finding")?;
    assert!(edit.range.is_empty());
    assert_eq!(edit.replacement, "z: _, ");
    Ok(())
}

#[test]
fn destructuring_assignment_only_uses_the_left_record() {
    let source = "fn f(mut d: Data) { Data { z: _, .. } = Data { z: 1, ..d }; }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert!(sites.first().is_some_and(|site| {
        check(site, &Facts::default()).is_none()
            && check(site, &facts(site, RecordFields::Required)).is_none()
            && source.get(usize::from(site.range.start())..usize::from(site.range.end()))
                == Some("Data { z: _, .. }")
    }));
}
