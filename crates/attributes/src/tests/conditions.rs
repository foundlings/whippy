use ra_ap_cfg::CfgOptions;
use ra_ap_intern::Symbol;
use ra_ap_syntax::{Edition, SourceFile, ast::HasAttrs};
use super::{AttributeError, Attributes, Selection};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn lower(source: &str) -> Attributes<String> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty(), "{:?}", parsed.errors());
    Attributes::lower(parsed.tree().attrs(), |meta| {
        meta.simple_name().map(|name| name.to_string())
    })
}

#[test]
fn nested_cfg_attr_preserves_order_and_target_specific_exclusion() -> TestResult {
    let attrs = lower(
        r##"
        #![warn(unused)]
        #![cfg_attr(test, allow(dead_code), cfg_attr(feature = r#"fast"#, expect(unused_variables)), cfg(not(windows)))]
        #![deny(unsafe_code)]
    "##,
    );
    let mut cfg = CfgOptions::default();
    let names = |cfg: &CfgOptions| -> Result<Vec<&str>, Box<dyn std::error::Error>> {
        let Selection::Active(selected) = attrs.select(cfg)? else {
            return Err("unexpected disabled scope".into());
        };
        Ok(selected.into_iter().map(String::as_str).collect())
    };
    assert_eq!(names(&cfg)?, ["warn", "deny"]);
    cfg.insert_atom(Symbol::intern("test"));
    assert_eq!(names(&cfg)?, ["warn", "allow", "deny"]);
    cfg.insert_key_value(Symbol::intern("feature"), Symbol::intern("fast"));
    assert_eq!(names(&cfg)?, ["warn", "allow", "expect", "deny"]);
    cfg.insert_atom(Symbol::intern("windows"));
    assert_eq!(attrs.select(&cfg)?, Selection::Inactive);
    Ok(())
}

#[test]
fn invalid_predicates_do_not_masquerade_as_inactive_code() {
    let attrs = lower("#![cfg(not(unix, windows))]");
    assert!(matches!(
        attrs.select(&CfgOptions::default()),
        Err(AttributeError::Predicate { .. })
    ));
}

#[test]
fn empty_any_and_all_have_opposite_truth_values() -> TestResult {
    let cfg = CfgOptions::default();
    assert_eq!(
        lower("#![cfg(all())]").select(&cfg)?,
        Selection::Active(Vec::new())
    );
    assert_eq!(lower("#![cfg(any())]").select(&cfg)?, Selection::Inactive);
    Ok(())
}

#[test]
fn observe_only_reached_conditions_even_when_the_item_is_inactive() -> TestResult {
    let source = "#![cfg_attr(any(), cfg(hidden))] #![cfg_attr(not(off), cfg(all(left, right)))] #![cfg(late)]";
    let attributes = lower(source);
    let mut conditions = Vec::new();
    let selection =
        attributes.select_observing(&CfgOptions::default(), &mut |name, value, range| {
            assert!(value.is_none());
            assert_eq!(
                source.get(usize::from(range.start())..usize::from(range.end())),
                Some(name)
            );
            conditions.push(name.to_owned());
        })?;
    assert_eq!(selection, Selection::Inactive);
    assert_eq!(conditions, ["off", "left", "right"]);
    Ok(())
}

#[test]
fn observe_all_values_even_in_a_short_circuited_group() -> TestResult {
    let source = r##"#![cfg(any(all(), feature = r#"raw"#, not(feature = "a\x62"), flag))]"##;
    let attributes = lower(source);
    let mut observed = Vec::new();
    let selection =
        attributes.select_observing(&CfgOptions::default(), &mut |name, value, range| {
            let span = source.get(usize::from(range.start())..usize::from(range.end()));
            observed.push((name.to_owned(), value.map(str::to_owned), span));
        })?;
    assert_eq!(selection, Selection::Active(Vec::new()));
    assert_eq!(
        observed,
        [
            (
                "feature".into(),
                Some("raw".into()),
                Some(r##"feature = r#"raw"#"##)
            ),
            (
                "feature".into(),
                Some("ab".into()),
                Some(r#"feature = "a\x62""#)
            ),
            ("flag".into(), None, Some("flag")),
        ]
    );
    Ok(())
}
