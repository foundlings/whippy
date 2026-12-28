use crate::numeric_token::checked_tokens;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "fn f() { let _ = (-44_8, 291_8, 0x9876_16, 2e1_32, 2e1_16, 8_128, 8_16u32); }",
        super::check,
    );
    assert_eq!(tokens, ["44_8", "0x9876_16", "2e1_32"]);
}
