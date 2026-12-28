use crate::extraction::control;
use whippy_evidence::Want;

#[test]
fn lowers_the_written_shape_and_requires_proof() {
    control(
        super::lower,
        r#"fn f() { answer.ok().expect("missing"); }"#,
        Some((Want::DebugDiscardedVariant, "answer.ok")),
    );
    control(super::lower, r#"fn f() { answer.ok().unwrap(); }"#, None);
}
