use crate::numeric_token::checked_tokens;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "#[custom = 001] fn f() { let _ = (0_09u32, -0007, 0_0, 0x07, 0o07, 0b01, 07.5, 07f32); }",
        super::check,
    );
    assert_eq!(tokens, ["0_09u32", "0007"]);
}
