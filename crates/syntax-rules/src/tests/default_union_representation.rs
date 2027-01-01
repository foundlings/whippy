use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_only_unqualified_unions_with_two_proven_nonzero_fields() {
    let source = r#"
        union Plain { left: u32, right: f32 }
        #[repr(C, packed)] union Stable { left: u32, right: f32 }
        #[repr(align(8), C)] union AlsoStable { left: u32, right: f32 }
        union One { left: u32, empty: () }
        union Array { left: [u8; 4], right: [u16; 2] }
        union Zero { left: [u8; 0], right: u32 }
        union Unknown { left: Thing, right: u32 }
        union Conditional { left: u32, #[cfg(any())] right: u32 }
        #[allow(clippy::default_union_representation)] union Quiet { left: u32, right: u32 }
    "#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
        .map(|candidate| {
            source
                .get(std::ops::Range::<usize>::from(candidate.range))
                .ok_or("span")
        })
        .collect::<Result<Vec<_>, _>>();
    assert_eq!(
        sites,
        Ok(vec![
            "union Plain { left: u32, right: f32 }",
            "union Array { left: [u8; 4], right: [u16; 2] }",
            "union Quiet { left: u32, right: u32 }", // Levels are applied at emission.
        ])
    );
}
