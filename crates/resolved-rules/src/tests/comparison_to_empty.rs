use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::Facts;

fn written(text: &str) -> Option<String> {
    let tree = SourceFile::parse(&format!("fn test() {{ {text} }}"), Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))?;
    assert!(site.check(&Facts::default()).is_none());
    Some(tree.syntax().text().slice(site.range).to_string())
}

#[test]
fn recognizes_only_the_written_candidate_shape() {
    assert_eq!(
        written("let _ = items == [];").as_deref(),
        Some("items == []")
    );
    assert!(written("let _ = items == [1];").is_none());
}

#[test]
fn lowers_explicit_print_arguments_with_original_source_ranges() {
    let source = "fn f(value: &str) { println!(\"{} {}\", value == \"\", value != \"\"); }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let lowered: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ra_ap_syntax::ast::MacroCall::cast)
        .flat_map(|call| super::Site::lower_printed(call.syntax(), Edition::Edition2024))
        .collect::<Vec<_>>();
    assert_eq!(lowered.len(), 2);
    assert_eq!(
        lowered
            .iter()
            .map(|site| parsed.tree().syntax().text().slice(site.range).to_string())
            .collect::<Vec<_>>(),
        ["value == \"\"", "value != \"\""]
    );
}
