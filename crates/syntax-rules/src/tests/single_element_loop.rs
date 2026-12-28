use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn handles_singletons_and_skips_complex_control_flow() {
    let source = SourceFile::parse(
        "fn f() {
            for x in [&2] { use_value(x); }
            for _ in [2] {}
            for x in [2] { if x == 2 { continue; } }
            for _ in [2] { for x in [3].iter() { use_value(x); } }
            for x in &[4..8] { use_value(x); }
            for x in [..8] { use_value(x); }
            for x in [2; 1] { use_value(x); }
         }",
        Edition::Edition2024,
    );
    let file = source.tree();
    let spans: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| super::check(&node))
        .map(|site| file.syntax().text().slice(site.range).to_string())
        .collect();
    assert_eq!(
        spans,
        [
            "for x in [&2] { use_value(x); }",
            "for x in [3].iter() { use_value(x); }",
            "&[4..8]",
            "for x in [..8] { use_value(x); }",
        ]
    );
}
