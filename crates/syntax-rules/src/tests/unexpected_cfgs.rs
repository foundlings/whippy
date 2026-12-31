use super::Vocabulary;
use ra_ap_syntax::TextRange;

#[test]
fn declarations_are_additive_and_ignore_value_strings() {
    let names = Vocabulary::declared(
        &[
            "cfg(with_one, with_two)".into(),
            "cfg(mode, values(\"other,name\"))".into(),
            "cfg(with_one)".into(),
        ],
        ["named"].into_iter(),
    );
    let range = TextRange::empty(4.into());
    for name in [
        "with_one",
        "with_two",
        "mode",
        "test",
        "feature",
        "target_arch",
        "unix",
        "r#doc",
    ] {
        assert!(names.check(name, Some("named"), range).is_none(), "{name}");
    }
    for name in ["other", "name", "target_typo", "r#missing"] {
        assert_eq!(
            names
                .check(name, Some("named"), range)
                .map(|site| site.range),
            Some(range)
        );
    }
}

#[test]
fn keep_unknown_inputs_distinct_from_allowing_any_name() {
    let any = Vocabulary::declared(&["cfg(any())".into()], std::iter::empty());
    let range = TextRange::empty(0.into());
    assert!(matches!(any, Vocabulary::Declared(_)));
    assert!(any.check("custom", None, range).is_none());
    assert!(any.check("feature", Some("missing"), range).is_some());
    for declaration in [
        "missing",
        "cfg(odd value)",
        "cfg(unterminated",
        "cfg(one,,two)",
        "cfg(one, any())",
        "cfg(values())",
        r#"cfg(feature, values(any(), "new"))"#,
        r#"cfg(feature, values("new", any()))"#,
        "cfg(feature, values()) trailing",
        "cfg(feature, values(none(), any()))",
    ] {
        assert!(
            matches!(
                Vocabulary::declared(&[declaration.into()], std::iter::empty()),
                Vocabulary::Unrecognized
            ),
            "{declaration}"
        );
    }
}

#[test]
fn value_sets_compose_without_leaking_between_names() {
    let declarations = Vocabulary::declared(
        &[
            r#"cfg(other, feature, values("comma,inside", "es\x63aped"))"#.into(),
            r#"cfg(another, values("absent"))"#.into(),
            "cfg(feature, values(none()))".into(),
        ],
        ["disabled"].into_iter(),
    );
    let range = TextRange::empty(0.into());
    for value in [
        None,
        Some("disabled"),
        Some("comma,inside"),
        Some("escaped"),
    ] {
        assert!(declarations.check("feature", value, range).is_none());
    }
    for value in ["absent", "comma", "inside", "disabled_extra"] {
        assert!(declarations.check("feature", Some(value), range).is_some());
    }
    let any = Vocabulary::declared(
        &["cfg(feature, values(any()))".into(), "cfg(feature)".into()],
        std::iter::empty(),
    );
    assert!(matches!(any, Vocabulary::Declared(_)));
    assert!(any.check("feature", None, range).is_none());
    assert!(any.check("feature", Some("unlisted"), range).is_none());
    assert!(any.check("different", None, range).is_some());
}

#[test]
fn docsrs_is_cargo_known_and_custom_values_remain_closed() {
    let range = TextRange::empty(0.into());
    let cargo = Vocabulary::declared(&[], std::iter::empty());
    assert!(cargo.check("docsrs", None, range).is_none());
    assert!(cargo.check("docsrs", Some("preview"), range).is_some());

    let extended = Vocabulary::declared(
        &[r#"cfg(docsrs, values("preview"))"#.into()],
        std::iter::empty(),
    );
    assert!(extended.check("docsrs", None, range).is_none());
    assert!(extended.check("docsrs", Some("preview"), range).is_none());
    assert!(extended.check("docsrs", Some("other"), range).is_some());
    assert!(extended.check("custom", None, range).is_some());
}
