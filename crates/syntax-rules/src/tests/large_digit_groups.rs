use crate::numeric_token::checked_tokens;
use crate::digit_grouping::GroupingIssue;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "fn f() { let _ = (2_43210, 1.13579_2, 0x12345_12345_u64, 1_2345, 12_123456_89_u64); }",
        |literal| super::check(&GroupingIssue::lower(literal)?),
    );
    assert_eq!(tokens, ["2_43210", "1.13579_2"]);
}
