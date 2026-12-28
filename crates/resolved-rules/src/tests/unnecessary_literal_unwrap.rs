use crate::extraction::control;
use whippy_evidence::Want;

#[test]
fn lowers_the_written_shape_and_requires_proof() {
    control(
        super::lower,
        r#"fn f() { (Some(3)).unwrap(); }"#,
        Some((Want::LiteralExtraction, "(Some(3))")),
    );
    control(super::lower, r#"fn f() { option.take().unwrap(); }"#, None);
}
