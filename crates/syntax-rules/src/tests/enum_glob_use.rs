use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_only_supported_private_enum_globs() {
    let parsed = SourceFile::parse(
        "use std::cmp::Ordering::*;\n\
         enum Choice { First, Second }\n\
         use self::Choice::*;\n\
         mod nested { use crate::Choice::*; }\n\
         mod other { pub enum State { Ready } }\n\
         use other::*;\n\
         use Choice::First;\n\
         mod exports { pub use std::cmp::Ordering::*; }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let root = parsed.tree().syntax().clone();
    let reports = super::collect(&root);
    assert_eq!(reports.len(), 3);
    assert!(reports.iter().all(|report| report.lint.name == super::LINT.name));
    assert!(reports.iter().all(|report| {
        let source = root.text().to_string();
        let start: usize = report.range.start().into();
        let end: usize = report.range.end().into();
        source.get(start..end).is_some_and(|text| text.starts_with("use "))
    }));
}

#[test]
fn leaves_unresolved_enum_paths_and_group_imports_unchecked() {
    let root = SourceFile::parse(
        "enum Choice { First } use unknown::Choice::*; use std::cmp::{Ordering, Reverse};",
        Edition::Edition2024,
    )
    .tree();
    assert!(super::collect(root.syntax()).is_empty());
}
