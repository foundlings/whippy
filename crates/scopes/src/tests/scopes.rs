use super::*;
use ra_ap_syntax::{SourceFile, Edition, ast::HasAttrs};
use whippy_levels::Workspace;
use ra_ap_intern::Symbol;

type TestResult = Result<(), Box<dyn std::error::Error>>;
const UNUSED: Lint<'static> = Lint {
    name: "unused_variables",
    groups: &["unused"],
    default: Level::Warn,
};
fn scope(text: &str) -> Scope {
    let parsed = SourceFile::parse(text, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    Scope::lower(parsed.tree().attrs())
}

#[test]
fn only_the_innermost_matching_expectation_is_fulfilled() -> TestResult {
    let levels = Workspace::parse("")?.package("[lints.rust]\nwarnings='deny'")?;
    let cfg = CfgOptions::default();
    let outer = scope("#![expect(unused_variables)]");
    let inner = scope(r##"#![expect(unused, unused_imports, reason=r#"inner, group"#,)]"##);
    let a = outer.select(&cfg)?.ok_or("outer")?;
    let b = inner.select(&cfg)?.ok_or("inner")?;
    assert_eq!(record(&levels, &UNUSED, &[&a, &b]), Decision::Expected);
    assert_eq!(a.pending().count(), 1);
    assert_eq!(
        b.pending()
            .map(|t| (t.name.as_str(), t.reason.as_deref()))
            .collect::<Vec<_>>(),
        [("unused_imports", Some("inner, group"))]
    );
    assert_eq!(
        inner.select(&cfg)?.ok_or("other unit")?.pending().count(),
        2
    );
    Ok(())
}

#[test]
fn warnings_and_group_overrides_respect_explicit_levels() -> TestResult {
    let levels = Workspace::parse("")?.package("[lints.rust]\nwarnings='deny'")?;
    let cfg = CfgOptions::default();
    let outer = scope("#![expect(warnings)]");
    let inner = scope("#![deny(unused)]");
    let a = outer.select(&cfg)?.ok_or("outer")?;
    let b = inner.select(&cfg)?.ok_or("inner")?;
    assert_eq!(
        record(&levels, &UNUSED, &[&a, &b]),
        Decision::Set(Level::Deny)
    );
    assert_eq!(a.pending().count(), 1);
    assert_eq!(record(&levels, &UNUSED, &[&a]), Decision::Expected);
    assert_eq!(a.pending().count(), 0);
    Ok(())
}

#[test]
fn cfg_and_forbid_control_tool_lints() -> TestResult {
    let workspace = Workspace::parse("")?;
    let lint = Lint {
        name: "clippy::unwrap_used",
        groups: &["clippy::restriction"],
        default: Level::Allow,
    };
    let source =
        scope("#![deny(clippy::restriction)] #![cfg_attr(test,allow(clippy :: unwrap_used))]");
    let mut cfg = CfgOptions::default();
    let normal = source.select(&cfg)?.ok_or("normal")?;
    assert_eq!(
        record(&workspace.package("")?, &lint, &[&normal]),
        Decision::Set(Level::Deny)
    );
    cfg.insert_atom(Symbol::intern("test"));
    let test = source.select(&cfg)?.ok_or("test")?;
    assert_eq!(
        record(&workspace.package("")?, &lint, &[&test]),
        Decision::Set(Level::Allow)
    );
    let forbidden = workspace.package("[lints.clippy]\nunwrap_used='forbid'")?;
    assert_eq!(
        record(&forbidden, &lint, &[&test]),
        Decision::Set(Level::Forbid)
    );
    Ok(())
}

#[test]
fn malformed_active_reason_is_an_error() -> TestResult {
    let cfg = CfgOptions::default();
    assert!(
        scope("#![cfg(any())] #![expect(dead_code)]")
            .select(&cfg)?
            .is_none()
    );
    assert!(
        scope("#![cfg_attr(any(),allow(dead_code, reason=7))]")
            .select(&cfg)?
            .is_some()
    );
    assert!(matches!(
        scope("#![allow(dead_code, reason=7)]").select(&cfg),
        Err(Error::Invalid(_))
    ));
    Ok(())
}
