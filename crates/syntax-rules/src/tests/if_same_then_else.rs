use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn comments_do_not_change_a_block_but_let_bindings_do() {
    let source = "fn f() {
        if a { value } else if b { /* detail */ value } else { other }
        if let Some(value) = x { value } else { value }
        if a { todo!() } else { todo!() }
        if b { call(); unimplemented!(); } else { call(); unimplemented!(); }
    }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let spans: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .filter_map(|branch| super::check(&branch))
        .map(|candidate| {
            parsed
                .tree()
                .syntax()
                .text()
                .slice(candidate.range)
                .to_string()
        })
        .collect();
    assert_eq!(spans, ["{ value }"]);
}
