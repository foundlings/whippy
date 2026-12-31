use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn lowered(source: &str) -> usize {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| super::lower(node).is_some())
        .count()
}

#[test]
fn lowers_direct_match_if_and_fallback_forms() {
    assert_eq!(
        lowered(
            "fn f(value: Option<u8>) {\
             let _ = match value.as_ref() { Some(item) => std::slice::from_ref(item), None => &[] };\
             let _ = if let Some(item) = value.as_ref() { std::slice::from_ref(item) } else { &[] };\
             let _ = value.as_ref().map_or_else(Default::default, std::slice::from_ref);\
             let _ = value.as_ref().map(std::slice::from_ref).unwrap_or_default();\
             }"
        ),
        4
    );
}

#[test]
fn rejects_nonempty_and_extra_arm_shapes() {
    assert_eq!(
        lowered(
            "fn f(value: Option<u8>) {\
             let _ = value.as_ref().map_or(&[0][..], std::slice::from_ref);\
             let _ = match value.as_ref() { Some(0) => &[], Some(item) => std::slice::from_ref(item), None => &[] };\
             }"
        ),
        0
    );
}

#[test]
fn zero_end_is_independent_of_literal_value() {
    for (fallback, expected) in [
        ("&[123][..0]", 1),
        ("&[123][..1]", 0),
        ("&[effect()][..0]", 0),
    ] {
        assert_eq!(
            lowered(&format!(
                "fn f() {{ x.as_ref().map_or_else(|| {fallback}, std::slice::from_ref); }}"
            )),
            expected
        );
    }
}

#[test]
fn qualified_argument_is_not_the_pattern_binding() {
    assert_eq!(
        lowered(
            "fn f() { match x.as_ref() { Some(item) => std::slice::from_ref(other::item), None => &[] } }"
        ),
        0
    );
}
