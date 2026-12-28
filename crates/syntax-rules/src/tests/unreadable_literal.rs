use crate::numeric_token::checked_tokens;
use crate::digit_grouping::GroupingIssue;

#[test]
fn checks_written_numeric_tokens() {
    let tokens = checked_tokens(
        "fn f() { let _ = (543210, 0xED1456, 7.012345e3, 0b110101, 1_23456, 0o16543, 1e0_000000); }",
        |literal| super::check(&GroupingIssue::lower(literal)?),
    );
    assert_eq!(tokens, ["543210", "0xED1456", "7.012345e3", "0b110101"]);
}
