use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn lowers_explicit_print_arguments_with_original_source_ranges() {
    let source = "fn f(value: &str) { println!(\"{} {}\", value == \"\", value != \"\"); }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let mut lowered = Vec::new();
    for node in parsed.tree().syntax().descendants() {
        let _invocation = whippy_invocation_rules::Invocation::lower_with_arguments(
            &node,
            Edition::Edition2024,
            &whippy_invocation_rules::FormatWrappers::default(),
            |_, _| {},
            |expr, source| {
                lowered.extend(whippy_resolved_rules::comparison_to_empty::Site::printed(
                    &node, &expr, source,
                ));
            },
        );
    }
    assert_eq!(lowered.len(), 2);
    assert_eq!(
        lowered
            .iter()
            .map(|site| parsed.tree().syntax().text().slice(site.range).to_string())
            .collect::<Vec<_>>(),
        ["value == \"\"", "value != \"\""]
    );
}
