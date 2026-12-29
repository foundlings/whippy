use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn mismatched_arithmetic_is_reported_once_and_matching_operator_is_quiet() {
    let tree = SourceFile::parse("struct N(i32); impl std::ops::Add for N { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 - rhs.0) } } impl std::ops::Add for N { type Output = Self; fn add(self, rhs: Self) -> Self { Self(self.0 + rhs.0) } }", Edition::CURRENT).tree();
    let found = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .count();
    assert_eq!(found, 1);
}
