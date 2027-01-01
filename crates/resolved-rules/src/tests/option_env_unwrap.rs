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
    control(
        super::lower,
        r#"fn f() { std::option_env!("VALUE").unwrap(); }"#,
        None,
    );
    control(
        super::lower,
        r#"use std::option_env as lookup; fn f() { lookup!("VALUE").unwrap(); }"#,
        None,
    );
    control(
        super::lower,
        r#"fn f() { let saved = option_env!("VALUE"); saved.unwrap(); }"#,
        None,
    );
    control(
        super::lower,
        r#"fn f() { option_env!("VALUE").unwrap_or_default(); }"#,
        None,
    );
}
