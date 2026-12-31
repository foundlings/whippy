use ra_ap_syntax::{AstNode, Edition, SourceFile};
#[test]
fn selects_written_pointer_casts() {
    let tree = SourceFile::parse(
        "fn f(p: *const [u8]) { let _ = p as *const [u16]; }",
        Edition::Edition2024,
    )
    .tree();
    let mut sites = Vec::new();
    for node in tree.syntax().descendants() {
        super::collect(&node, &mut sites);
    }
    assert_eq!(sites.len(), 1);
}

#[test]
fn nested_blocks_share_one_cast_question() {
    let source = "fn f(p: *const [u8]) -> *const [u16] { { { p as _ } } }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut sites = Vec::new();
    for node in tree.syntax().descendants() {
        super::collect(&node, &mut sites);
    }
    let starts: Vec<_> = sites
        .iter()
        .map(|site| usize::from(site.range.start()))
        .collect();
    assert_eq!(
        starts,
        source
            .rmatch_indices('{')
            .map(|(offset, _)| offset)
            .collect::<Vec<_>>()
    );
    let questions: std::collections::BTreeSet<_> =
        sites.iter().map(|site| site.question()).collect();
    assert_eq!(questions.len(), 1);
}
