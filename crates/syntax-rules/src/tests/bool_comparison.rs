use super::lower;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_only_supported_shapes() {
    for (expression, count) in [
        ("flag == false", 1_usize),
        ("flag < other", 1),
        ("flag >= other", 0),
        ("true == false", 0),
        ("read() == false", 0),
        ("unsafe { STATIC == true }", 0),
    ] {
        let source = format!("fn f() {{ let _ = {expression}; }}");
        let observed = SourceFile::parse(&source, Edition::Edition2024)
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| lower(&node))
            .count();
        assert_eq!(observed, count, "{expression}");
    }
}

#[test]
fn local_call_evidence_is_required_for_macro_operands() -> Result<(), String> {
    use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};
    for expression in [
        "false == m!(read)",
        "(m!(read) == true) as usize",
        "value < m!(read)",
        "m!(read) > value",
    ] {
        let source = format!("fn f(value: bool) {{ let _ = {expression}; }}");
        let site = SourceFile::parse(&source, Edition::Edition2024)
            .tree()
            .syntax()
            .descendants()
            .find_map(|node| lower(&node))
            .ok_or_else(|| format!("missing site for {expression}"))?;
        assert_eq!(
            site.asks()
                .filter(|ask| ask.want == Want::LocalBooleanCall)
                .count(),
            1
        );
        for proven in [false, true] {
            let facts: Facts = site
                .asks()
                .map(|ask| Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer: Answer::Holds(ask.want != Want::LocalBooleanCall || proven),
                })
                .collect();
            assert_eq!(site.check(&facts).is_some(), proven, "{expression}");
        }
    }
    Ok(())
}
