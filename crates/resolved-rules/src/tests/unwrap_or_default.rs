use crate::extraction::control;
use whippy_evidence::Want;

#[test]
fn lowers_the_written_shape_and_requires_proof() {
    control(
        super::lower,
        r#"fn f() { option.unwrap_or_else(u8::default); }"#,
        Some((Want::StandardDefaultFallback, "unwrap_or_else")),
    );
    control(
        super::lower,
        r#"fn f() { option.unwrap_or_default(); }"#,
        None,
    );
}
