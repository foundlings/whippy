use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowered(source: &str) -> Vec<String> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .map(|site| parsed.tree().syntax().text().slice(site.range).to_string())
        .collect()
}

#[test]
fn identifies_copy_self_box_temporaries_and_owned_standard_range() {
    let results = lowered(
        r#"
        #[derive(Copy, Clone)] struct Point { x: u8 }
        struct Entry { value: String }
        impl Clone for Point { fn clone(&self) -> Self { Self { ..*self } } }
        fn accepted() {
            let _entry = &mut Entry { ..*Box::new(Entry { value: String::new() }) };
            let _point = &mut Point { ..*Box::new(Point { x: 3 }) };
            let span = 2..9;
            let _range = span.start..span.end;
        }
        "#,
    );
    assert_eq!(results.len(), 4);
}

#[test]
fn rejects_non_copy_self_borrowed_boxes_mixed_ranges_and_custom_sources() {
    let results = lowered(
        r#"
        struct Entry { value: String }
        struct Bounds { start: u8, end: u8 }
        impl Clone for Entry { fn clone(&self) -> Self { Self { ..*self } } }
        fn rejected(first: std::ops::Range<u8>, second: std::ops::Range<u8>, custom: Bounds, borrowed: &std::ops::Range<u8>) {
            let _mixed = first.start..second.end;
            let _custom = custom.start..custom.end;
            let _borrowed = borrowed.start..borrowed.end;
            let _box = &mut Entry { ..*Box::new(Entry { value: String::new() }) };
        }
        "#,
    );
    assert!(results.is_empty());
}
