use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn respects_scopes_and_default_name_exemptions() {
    let file = SourceFile::parse(
        "fn sample(packet: u8) { let pasket = packet; { let orange = 0; } let ornange = 0; let lhs = 0; let rhs = 0; }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let mut findings = Vec::new();
    for function in tree.syntax().descendants().filter_map(ast::Fn::cast) {
        super::check(&function, &mut findings);
    }
    let names: Vec<_> = findings
        .iter()
        .map(|result| tree.syntax().text().slice(result.range).to_string())
        .collect();
    assert_eq!(names, ["pasket"]);
}
