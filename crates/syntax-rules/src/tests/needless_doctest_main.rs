use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn handles_rust_fences_with_a_single_plain_main() {
    let parsed = SourceFile::parse(
        concat!(
            "/// ~~~rust,no_run\n/// fn   main () -> () {}\n/// ~~~\n",
            "/// ```rust,ignore\n/// fn main() {}\n/// ```\n",
            "/// ```\n/// fn main() {}\n/// const C: u8 = 0;\n/// ```\nfn f() {}",
        ),
        Edition::CURRENT,
    );
    let tree = parsed.tree();
    let mut findings = Vec::new();
    for document in tree
        .syntax()
        .descendants()
        .filter_map(|node| crate::documentation::Document::lower(&node))
    {
        super::check(&super::Markup::lower(&document), &mut findings);
    }
    let spans: Vec<_> = findings
        .into_iter()
        .map(|hit| tree.syntax().text().slice(hit.range).to_string())
        .collect();
    assert_eq!(spans, ["fn   main"]);
}
