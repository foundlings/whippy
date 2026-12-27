use super::{Cast, Source};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn parameters_need_only_the_value_query_while_imports_can_name_variants() {
    let tree = SourceFile::parse(
        "fn f(x: E) { let _ = (x) as u8; let _ = E::X as u8; let _ = X as u8; { use E::X as x; let _ = x as u8; } }",
        Edition::Edition2024,
    )
    .tree();
    let queries: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Cast::lower(&node))
        .map(|cast| {
            (
                Source::Variant.question(&cast).is_some(),
                Source::Value.question(&cast).is_some(),
            )
        })
        .collect();
    assert_eq!(
        queries,
        [(false, true), (true, true), (true, true), (true, true)]
    );
}
