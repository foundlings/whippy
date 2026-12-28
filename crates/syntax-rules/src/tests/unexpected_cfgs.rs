use super::Vocabulary;
use ra_ap_syntax::TextRange;

#[test]
fn declarations_are_additive_and_ignore_value_strings() {
    let names = Vocabulary::declared(&[
        "cfg(with_one, with_two)".into(),
        "cfg(mode, values(\"other,name\"))".into(),
        "cfg(with_one)".into(),
    ]);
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
        assert!(names.check(name, range).is_none(), "{name}");
    }
    for name in ["other", "name", "target_typo", "r#missing"] {
        assert_eq!(names.check(name, range).map(|site| site.range), Some(range));
    }
}

#[test]
fn keep_unknown_inputs_distinct_from_allowing_any_name() {
    assert!(matches!(
        Vocabulary::declared(&["cfg(any())".into()]),
        Vocabulary::Any
    ));
    for declaration in [
        "missing",
        "cfg(odd value)",
        "cfg(unterminated",
        "cfg(one,,two)",
    ] {
        assert!(matches!(
            Vocabulary::declared(&[declaration.into()]),
            Vocabulary::Unrecognized
        ));
    }
}
