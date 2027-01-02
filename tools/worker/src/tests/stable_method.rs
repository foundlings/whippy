use ra_ap_syntax::{AstNode, SourceFile, ast};

use crate::stable_method::stability;

fn check(source: &str, needs_const: bool) -> anyhow::Result<Option<(String, String)>> {
    let parsed = SourceFile::parse(source, ra_ap_syntax::Edition::CURRENT);
    anyhow::ensure!(
        parsed.errors().is_empty(),
        "invalid test source: {:?}",
        parsed.errors()
    );
    let function = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::Fn::cast)
        .ok_or_else(|| anyhow::anyhow!("function missing"))?;
    stability(function.syntax(), needs_const).map_err(|reason| anyhow::anyhow!("{reason:?}"))
}

#[test]
fn reads_metadata_tokens_with_unusual_spacing() -> anyhow::Result<()> {
    let found = check(
        "#[stable ( feature = \"new_feature\" , since = \"1.80.2\" )] fn item() {}",
        false,
    )?;
    anyhow::ensure!(found == Some(("new_feature".into(), "1.80.2".into())));
    Ok(())
}

#[test]
fn const_stability_precedes_regular_stability_and_falls_back() -> anyhow::Result<()> {
    let preferred = check(
        "#[stable(feature = \"normal\", since = \"1.2.0\")] #[rustc_const_stable(feature = \"constant\", since = \"1.5.0\")] fn item() {}",
        true,
    )?;
    anyhow::ensure!(preferred == Some(("constant".into(), "1.5.0".into())));
    let fallback = check(
        "#[stable(feature = \"normal\", since = \"1.2.0\")] fn item() {}",
        true,
    )?;
    anyhow::ensure!(fallback == Some(("normal".into(), "1.2.0".into())));
    Ok(())
}
