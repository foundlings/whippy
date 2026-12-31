use super::LINT;
use crate::string_sites::reports;

#[test]
fn recognizes_only_standard_nonempty_split_receivers() {
    assert!(reports("s.splitn(0, ',')", &LINT));
    assert!(reports("s.rsplitn(1, ',')", &LINT));
    assert!(reports("s.splitn_mut(0, ',')", &LINT));
    assert!(reports("s.rsplitn_mut(1, ',')", &LINT));
    assert!(!reports("s.splitn(2, ',')", &LINT));
    assert!(reports("s.splitn(0, ',').count()", &LINT));
}

#[test]
fn requests_worker_constant_evidence_for_written_constant_expressions() -> Result<(), &'static str>
{
    use ra_ap_syntax::{AstNode, Edition, SourceFile};
    use whippy_evidence::Want;

    let parsed = SourceFile::parse(
        "fn f(s: &str) { const ZERO: usize = 0; let _ = s.splitn(ZERO + 1, ','); }",
        Edition::Edition2024,
    );
    let call = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node))
        .ok_or("missing split site")?;
    assert!(
        call.questions()
            .any(|question| question.want == Want::DirectConstant)
    );
    Ok(())
}
