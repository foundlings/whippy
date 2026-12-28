use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn only_checks_the_immediate_first_statement() {
    let source = SourceFile::parse(
        "fn run() { let mut a = Default::default(); a.count = 1; let mut b = Default::default(); let stop = 0; b.count = stop; }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| ast::StmtList::cast(node).and_then(|list| Site::lower(&list)))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}
