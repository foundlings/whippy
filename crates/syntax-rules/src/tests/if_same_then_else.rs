use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn compares_inter_statement_comments_but_not_comments_inside_or_after_the_tail() {
    let source = "fn f() {
        if a { value } else if b { /* detail */ value } else { other }
        if b { kept } else if a { kept /* detail */ } else { other }
        if a { /*same*/ value } else { /*same*/ value }
        if a { /*one*/ call(); } else { /*two*/ call(); }
        if b { call(); /* comment */ value } else { call(); value }
        if a { call(); /* comment */ } else { call(); }
        if a { 1 /*a*/ + 2 } else { 1 /*b*/ + 2 }
        if a {
            // Item comment
            const FLAG: bool = true;
            FLAG
        } else {
            const FLAG: bool = true;
            FLAG
        }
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
    assert_eq!(spans, ["{ kept }", "{ /*same*/ value }", "{ 1 /*a*/ + 2 }"]);
}
