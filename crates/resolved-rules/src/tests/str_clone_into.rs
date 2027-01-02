use ra_ap_syntax::AstNode;
use ra_ap_syntax::{Edition, SourceFile};

fn replacements(source_text: &str) -> Vec<String> {
    let source = SourceFile::parse(source_text, Edition::Edition2024);
    source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node).map(|site| site.replacement))
        .collect()
}

#[test]
fn lowers_string_owned_assignments_and_keeps_the_exact_destination_form() {
    let found = replacements(
        "fn a(mut dst: String, src: &str) { dst = src.to_owned(); }\n\
         fn b(dst: &mut String, src: &str) { *dst = src.to_owned(); }\n\
         fn c(mut dst: String, src: &str) { dst = ToOwned::to_owned(src); }\n\
         fn d(dst: &mut String, src: &str) { *dst = ToOwned::to_owned(src); }\n\
         fn e(dst: &mut Box<String>, src: &str) { **dst = src.to_owned(); }",
    );
    assert_eq!(
        found,
        [
            "src.clone_into(&mut dst)",
            "src.clone_into(dst)",
            "ToOwned::clone_into(src, &mut dst)",
            "ToOwned::clone_into(src, dst)",
            "src.clone_into(&mut (*dst))",
        ]
    );
}

#[test]
fn ignores_other_assignment_shapes() {
    let found = replacements("fn a(mut dst: String, src: &str) { dst += src; }");
    assert!(found.is_empty());
}
