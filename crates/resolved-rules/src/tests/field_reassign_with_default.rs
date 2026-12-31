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
        .filter_map(ast::StmtList::cast)
        .flat_map(|list| Site::lower(&list))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
}
