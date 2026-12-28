use crate::numeric_token::checked_tokens;
use crate::digit_grouping::GroupingIssue;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "fn f() { let _ = (8_74_142, 2_345.8765, 1_234_, 7_120_851, 0x1_BC_DE, 1.234_5); }",
        |literal| super::check(&GroupingIssue::lower(literal)?),
    );
    assert_eq!(tokens, ["8_74_142", "2_345.8765", "1_234_"]);
}
