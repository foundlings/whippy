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

#[test]
fn entry_and_block_forms_require_worker_evidence() {
    for (source, method) in [
        (
            "fn f() { map.entry(1).or_insert(Vec::new()); }",
            "or_insert",
        ),
        (
            "fn f() { map.entry(1).or_insert_with(Default::default); }",
            "or_insert_with",
        ),
        (
            "fn f() { number.unwrap_or({ i32::default() }); }",
            "unwrap_or",
        ),
    ] {
        control(
            super::lower,
            source,
            Some((Want::StandardDefaultFallback, method)),
        );
    }
    control(
        super::lower,
        "fn f() { custom.or_insert(Vec::new()); }",
        None,
    );
    control(super::lower, "fn f() { map.entry(0).or_insert(42); }", None);
}
