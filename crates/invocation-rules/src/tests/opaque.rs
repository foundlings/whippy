use super::macros;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn names_derives_and_attribute_macros_but_not_builtins_or_helpers() {
    let found = SourceFile::parse(
        "#[derive(Debug, serde::Serialize)] struct S { #[serde(skip)] a: u8 }
         #[tokio::test] async fn t() {}
         #[async_trait] impl T for S {}
         #[inline] #[rustfmt::skip] #[allow(x)] fn f() {}",
        Edition::Edition2024,
    )
    .tree()
    .syntax()
    .descendants()
    .flat_map(|node| macros(&node))
    .map(|(_, name)| name)
    .collect::<Vec<_>>();
    assert_eq!(found, ["serde::Serialize", "tokio::test", "async_trait"]);
}
