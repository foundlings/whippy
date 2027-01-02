use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn findings(source: &str) -> Vec<String> {
    let file = SourceFile::parse(source, Edition::Edition2024);
    let tree = file.tree();
    tree.syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|finding| tree.syntax().text().slice(finding.range).to_string())
        .collect()
}

#[test]
fn identifies_inline_modules_but_not_outline_modules() {
    assert_eq!(
        findings("mod outer { pub mod inner { fn work() {} } } pub mod empty {} mod outline;"),
        [
            "mod outer { pub mod inner { fn work() {} } }",
            "pub mod inner { fn work() {} }",
            "pub mod empty {}"
        ]
    );
}

#[test]
fn ignores_conditionally_compiled_modules_and_descendants() {
    assert!(
        findings(
            "#[cfg(any())] mod disabled { mod nested {} } #[cfg_attr(any(), cfg(any()))] mod also_disabled { mod nested {} } mod normal { mod nested {} }"
        ) == ["mod normal { mod nested {} }", "mod nested {}"]
    );
}

#[test]
fn ignores_test_modules_and_nested_test_modules() {
    assert_eq!(
        findings(
            "#[cfg(test)] mod tests { mod nested {} } mod production { #[cfg(test)] mod tests { mod nested {} } mod ordinary {} }"
        ),
        [
            "mod production { #[cfg(test)] mod tests { mod nested {} } mod ordinary {} }",
            "mod ordinary {}"
        ]
    );
}

#[test]
fn preserves_visibility_and_candidate_ranges() {
    assert_eq!(
        findings("pub(crate) mod visible { pub(super) mod nested {} }"),
        [
            "pub(crate) mod visible { pub(super) mod nested {} }",
            "pub(super) mod nested {}"
        ]
    );
}
