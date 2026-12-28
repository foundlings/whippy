use crate::numeric_token::checked_tokens;
use crate::digit_grouping::GroupingIssue;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "fn f() { let _ = (0b110_01, 0o53_621_04, 0x2_FE_BED, 0x2_FE_BD, 0x_FE_BD, 0b1_110_011, 0x12345678_1234_1234_1234_123456789012_u128); }",
        |literal| super::check(&GroupingIssue::lower(literal)?),
    );
    assert_eq!(tokens, ["0b110_01", "0o53_621_04", "0x2_FE_BED"]);
}
