use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn recognizes_unit_default_call_and_skips_other_defaults() -> Result<(), Box<dyn std::error::Error>>
{
    let source = "#[derive(Default)] struct Unit; struct Record(u8); impl Unit { fn make() -> Self { Self::default() } } impl Record { fn make() -> Self { Self::default() } }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let findings = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(findings.len(), 1);
    assert_eq!(
        source.get(std::ops::Range::<usize>::from(
            findings.first().ok_or("missing finding")?.range
        )),
        Some("Self::default()")
    );
    Ok(())
}

#[test]
fn reports_direct_qualified_unit_default_and_removes_qualified_syntax()
-> Result<(), Box<dyn std::error::Error>> {
    let source = "#[derive(Default)] struct Marker; struct Data(u32); fn main() { let _ = <Marker>::default(); let _ = <_>::default(); let _ = <Marker as Default>::default(); let _ = <Data>::default(); }";
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let calls = file
        .tree()
        .syntax()
        .descendants()
        .filter_map(ra_ap_syntax::ast::CallExpr::cast)
        .collect::<Vec<_>>();
    let call = calls
        .iter()
        .find(|call| call.syntax().text().to_string() == "<Marker>::default()")
        .ok_or("missing direct qualified call")?;
    let [open, suffix] = super::qualified_removals(call.syntax()).ok_or("missing removals")?;
    assert_eq!(source.get(std::ops::Range::<usize>::from(open)), Some("<"));
    assert_eq!(
        source.get(std::ops::Range::<usize>::from(suffix)),
        Some(">::default()")
    );
    assert!(super::check(call.syntax()).is_some());
    for call in calls
        .iter()
        .filter(|call| call.syntax().text().to_string() != "<Marker>::default()")
    {
        assert!(super::qualified_removals(call.syntax()).is_none());
    }
    Ok(())
}
