use crate::numeric_token::checked_tokens;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "fn f() { let _ = (5.1_f32, 310_u16, 0xAF_u8, 5.1f32, 310u16, 5_000, 0xBF32, 5_f32, 1e1_f64); }",
        super::check,
    );
    assert_eq!(
        tokens,
        ["5.1_f32", "310_u16", "0xAF_u8", "5_f32", "1e1_f64"]
    );
}
