use crate::numeric_token::checked_tokens;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "fn f() { let _ = (0x1AcE_u32, 0xACE_i32, 0xace_usize, 1E1f32); shape!(0xBEe); }",
        super::check,
    );
    assert_eq!(tokens, ["0x1AcE_u32"]);
}
