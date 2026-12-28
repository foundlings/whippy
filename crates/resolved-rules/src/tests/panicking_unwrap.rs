use crate::extraction::control;
use whippy_evidence::Want;

#[test]
fn lowers_the_written_shape_and_requires_proof() {
    control(
        super::lower,
        r#"fn f() { if x.is_none() { x.unwrap(); } }"#,
        Some((Want::PanickingExtraction, "x.unwrap")),
    );
    control(super::lower, r#"fn f() { x.unwrap(); }"#, None);
}
