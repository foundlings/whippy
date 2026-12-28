use crate::extraction::control;
use whippy_evidence::Want;

#[test]
fn lowers_the_written_shape_and_requires_proof() {
    control(
        super::lower,
        r#"fn f() { option_env!("VALUE").unwrap(); }"#,
        Some((Want::BuiltinOptionEnv, "option_env!")),
    );
    control(
        super::lower,
        r#"fn f() { custom_option_env!("VALUE").unwrap(); }"#,
        None,
    );
}
