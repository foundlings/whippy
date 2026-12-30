use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_adjacent_branch_assignments() {
    let parsed = SourceFile::parse(
        "fn f(flag: bool) { let value; if flag { value = 1; } else { value = 2; } }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let found: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node)?.resolve(None))
        .collect();
    assert_eq!(found.len(), 1);
}

#[test]
fn dependencies_leave_only_the_independent_suffix() {
    for (body, expected) in [
        ("if flag { a=1; b=a; } else { a=3; b=a; }", Some("let b;")),
        ("if flag { a=1; b=2; } else { b=3; a=4; }", None),
        ("if flag { a=1; b=2; } else { a=3; }", None),
        ("if flag { a=1; b=2; } else { a=3; b=4; }", Some("if")),
    ] {
        let source = format!("fn f(flag: bool) {{ let a; let b; {body} }}");
        let parsed = SourceFile::parse(&source, Edition::Edition2024);
        assert!(parsed.errors().is_empty());
        let ranges: Vec<_> = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::Site::lower(&node))
            .map(|site| site.range)
            .collect();
        assert_eq!(ranges.len(), usize::from(expected.is_some()), "{body}");
        if let (Some(range), Some(prefix)) = (ranges.first(), expected) {
            assert!(
                source
                    .get(usize::from(range.start())..usize::from(range.end()))
                    .is_some_and(|s| s.starts_with(prefix))
            );
        }
    }
}
