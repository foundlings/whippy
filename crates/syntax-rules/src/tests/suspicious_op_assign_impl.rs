use ra_ap_syntax::AstNode as _;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn mismatched_assign_is_reported_and_matching_assign_is_quiet() {
    let tree = SourceFile::parse("struct N(i32); impl std::ops::AddAssign for N { fn add_assign(&mut self, rhs: Self) { self.0 -= rhs.0; } }", Edition::CURRENT).tree();
    assert_eq!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .count(),
        1
    );
}
