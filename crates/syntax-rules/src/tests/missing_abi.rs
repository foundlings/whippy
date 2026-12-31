use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn finds_omitted_abi_on_extern_functions_pointers_and_blocks() -> Result<(), &'static str> {
    let text = "extern fn function() {}\n\
        type Pointer = extern fn();\n\
        unsafe extern { fn block(); }\n\
        extern \"C\" fn explicit() {}\n\
        type ExplicitPointer = extern \"system\" fn();\n\
        unsafe extern \"C\" { fn explicit_block(); }\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let candidates = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 3);
    for candidate in candidates {
        let start = usize::from(candidate.range.start());
        assert_eq!(text.get(start..start + 6), Some("extern"));
    }
    Ok(())
}

#[test]
fn ignores_non_extern_syntax_and_explicit_abis() {
    let text = "fn ordinary() {}\n\
        extern crate std;\n\
        type OrdinaryPointer = fn();\n\
        type ExplicitPointer = extern \"C\" fn();\n\
        unsafe extern \"system\" { fn imported(); }\n\
        const TEXT: &str = \"extern fn fake()\";\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    assert!(
        tree.syntax()
            .descendants()
            .filter_map(|node| super::check(&node))
            .collect::<Vec<_>>()
            .is_empty()
    );
}
