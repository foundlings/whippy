use super::Access;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn nearest_execution_boundary_controls_constant_indexes() {
    let source = r#"
        const A: u8 = values[0];
        static B: u8 = values[1];
        const fn read() -> u8 {
            let nested = || values[2];
            fn runtime() -> u8 { values[3] }
            values[4]
        }
        fn read_again() {
            let _ = [values[5]; lengths[6]];
            let _ = const { values[7] };
            let _ = values[8];
        }
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let decisions: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Access::lower(&node))
        .map(|access| access.in_constant_context())
        .collect();
    assert_eq!(
        decisions,
        [true, true, false, false, true, false, true, true, false]
    );
}
