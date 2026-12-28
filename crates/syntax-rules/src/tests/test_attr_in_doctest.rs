use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_once_per_eligible_fence_and_ignores_string_contents() {
    let parsed = SourceFile::parse(
        r##"/// ```rust
           /// let sample = "#[test]";
           /// // #[test]
           /// #[test]
           /// fn a() {}
           /// #[test]
           /// fn b() {}
           /// ```
           /// ```test_harness
           /// #[test]
           /// fn c() {}
           /// ```
           fn f() {}"##,
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let mut findings = Vec::new();
    for doc in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&doc), &mut findings);
    }
    let spans: Vec<_> = findings
        .into_iter()
        .map(|hit| {
            let start = usize::from(hit.range.start());
            tree.syntax()
                .text()
                .to_string()
                .get(start..)
                .and_then(|suffix| suffix.lines().nth(1))
                .map(str::trim)
                .map(str::to_owned)
        })
        .collect();
    assert_eq!(spans, [Some("/// fn a() {}".to_owned())]);
}
