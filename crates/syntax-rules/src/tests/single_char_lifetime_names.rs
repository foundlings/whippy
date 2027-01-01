use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_only_short_lifetime_declarations_with_the_full_token_span() {
    let source = "
        struct Pair<'a, 'b>(&'a str, &'b str);
        impl<'x, 'y> Pair<'x, 'y> {}
        fn first<'z>(value: &'z str, _: &'_ str) -> &'z str { value }
        fn descriptive<'src>(value: &'src str) -> &'src str { value }
        fn main() { 'a: { break 'a; } }
    ";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let labels: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert_eq!(labels, ["'a", "'b", "'x", "'y", "'z"]);
}

#[test]
fn matches_the_pinned_struct_impl_and_function_sites() {
    let source = "
        struct DiagnosticCtx<'a, 'b> where 'a: 'b {
            source: &'a str,
            unit: &'b (),
        }
        impl<'a, 'b> DiagnosticCtx<'a, 'b> {
            fn new(source: &'a str, unit: &'b ()) -> Self {
                Self { source, unit }
            }
        }
        fn split_once<'a>(base: &'a str, other: &'_ str) -> &'a str { base }
    ";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let labels: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert_eq!(labels, ["'a", "'b", "'a", "'b", "'a"]);
}

#[test]
fn excludes_uses_placeholders_long_names_labels_and_macro_tokens() {
    let source = "
        macro_rules! declare { () => { struct Hidden<'a>(&'a str); } }
        struct Visible<'source>(&'source str);
        fn borrow<'_name, 'ab>(value: &'_ str, other: &'ab str) -> &'ab str {
            'label: { let _ = value; other }
        }
        fn higher_ranked(_: impl for<'_> Fn(&'_ str)) {}
    ";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut candidates = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let labels: Vec<_> = candidates
        .iter()
        .filter_map(|candidate| source.get(std::ops::Range::from(candidate.range)))
        .collect();
    assert!(labels.is_empty());
}
