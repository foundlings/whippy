use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn combines_visible_names_per_scope_without_leaking_into_functions() {
    let source = r#"
        fn sample(mut a: u8, b: u8, c: u8, d: u8) {
            fn separate(e: u8, f: u8) {}
            { let a = 0; }
            { let e = 0; }
            match 4 { f => { let g = 0; } }
        }
        trait Extension { fn ignored(a: u8, b: u8, c: u8, d: u8, e: u8) {} }
        fn unicode(h: u8, i: u8, j: u8, k: u8, é: u8) {}
        fn below(l: u8, m: u8, n: u8, o: u8) {
            for p in 0..1 {}
            if let Some(q) = Some(0) {}
            let _ = |r: u8| r;
            #[cfg(any())]
            let s = 0;
        }
    "#;
    let file = SourceFile::parse(source, Edition::Edition2024);
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut candidates = Vec::new();
    for function in tree.syntax().descendants().filter_map(ast::Fn::cast) {
        super::check(&function, &mut candidates);
    }
    let anchors: Vec<_> = candidates
        .iter()
        .map(|candidate| {
            tree.syntax()
                .text()
                .slice(candidate.candidate.range)
                .to_string()
        })
        .collect();
    assert_eq!(anchors, ["a", "a", "a", "h"]);
}
