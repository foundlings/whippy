use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn only_unguarded_unconditional_literal_arms_cover_later_literals() {
    let parsed = SourceFile::parse(
        r#"fn f(x: &str, condition: bool) {
            match x {
                "a" if condition => (),
                "a" => (),
                "a" if condition => (),
                #[cfg(any())] "b" => (),
                "b" => (),
                "b" => (),
                _ => (),
            }
            match x { "b" => (), _ => () }
        }"#,
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let mut candidates = Vec::new();
    for node in parsed.tree().syntax().descendants() {
        super::check(&node, &mut candidates);
    }
    let lines = candidates
        .iter()
        .map(|c| {
            parsed
                .tree()
                .syntax()
                .text()
                .slice(..c.range.start())
                .to_string()
                .lines()
                .count()
        })
        .collect::<Vec<_>>();
    assert_eq!(lines, [5, 8]);
}
