use super::Body;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_closures_separately_and_inherits_nearest_written_limit() {
    let parsed = SourceFile::parse(
        r#"#[clippy::cognitive_complexity = "1"]
        mod controls {
            fn check(value: u32) {
                let check_inner = || {
                    match value {
                        1 => (),
                        value if value == 2 => (),
                        _ => (),
                    }
                };
                let _ = check_inner;
            }
            #[clippy::cognitive_complexity = "2"]
            fn limited() { if true {} }
            #[test]
            fn test_is_skipped() { if true {} }
        }"#,
        Edition::CURRENT,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let bodies: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| Body::lower(&node))
        .collect();
    assert_eq!(bodies.len(), 3);
    let found: Vec<_> = bodies.iter().filter_map(|body| body.check(25)).collect();
    assert_eq!(found.len(), 1);
}
