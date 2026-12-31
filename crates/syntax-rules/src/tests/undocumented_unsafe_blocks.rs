#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use super::{UnsafeBlock, check};
use ra_ap_syntax::AstNode;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_only_unsafe_blocks_without_a_preceding_safety_comment() {
    let source = r#"
unsafe fn declaration_only() {}
fn inspect(pointer: *const u8) -> (u8, u8, u8) {
    // A regular comment does not explain the unsafe operation.
    let first = unsafe { *pointer };
    // SAFETY: the caller provides a valid readable pointer.
    let second = unsafe { *pointer };
    // SAFETY:
    // The caller provides a valid readable pointer.
    let third = unsafe { *pointer };
    let safe = 7;
    let _ = safe;
    (first, second, third)
}
"#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| UnsafeBlock::lower(&node, source))
        .filter_map(check)
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].lint.name, "clippy::undocumented_unsafe_blocks");
    assert_eq!(sites[0].message, "unsafe block missing a safety comment");
    assert_eq!(
        source
            .get(std::ops::Range::<usize>::from(sites[0].range))
            .ok_or("unsafe block span"),
        Ok("unsafe { *pointer }")
    );
}

#[test]
fn safety_comment_covers_only_the_following_assignment() {
    let source = "fn read(p: *const (u8, u8)) {
        let (a, b);
        // SAFETY: p points to two initialized bytes.
        (a, b) = unsafe { *p };
        let c;
        c = unsafe { *p };
    }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let starts: Vec<usize> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| UnsafeBlock::lower(&node, source))
        .filter_map(check)
        .map(|candidate| candidate.range.start().into())
        .collect();
    assert_eq!(
        starts,
        source.rfind("unsafe").into_iter().collect::<Vec<_>>()
    );
}
