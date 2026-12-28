use crate::extraction::control;
use whippy_evidence::Want;

#[test]
fn lowers_the_written_shape_and_requires_proof() {
    control(
        super::lower,
        r#"fn f() { answer.err().expect("missing"); }"#,
        Some((Want::DebugDiscardedVariant, "err()")),
    );
    control(
        super::lower,
        r#"fn f() { answer.ok().expect("missing"); }"#,
        None,
    );
}
