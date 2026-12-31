use ra_ap_syntax::AstNode;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn reports_only_supported_private_enum_globs() {
    let parsed = SourceFile::parse(
        "use std::cmp::Ordering::*;\n\
         enum Choice { First, Second }\n\
         use self::Choice::*;\n\
         mod nested { use crate::Choice::*; fn selected() { let _ = First; } }\n\
         mod other { pub enum State { Ready } }\n\
         use other::*;\n\
         mod exports { pub use std::cmp::Ordering::*; }\n\
         fn main() { let _ = (Less, First); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let root = parsed.tree().syntax().clone();
    let reports = super::collect(&root);
    assert_eq!(reports.len(), 3);
    assert!(
        reports
            .iter()
            .all(|report| report.lint.name == super::LINT.name)
    );
    assert!(reports.iter().all(|report| {
        let source = root.text().to_string();
        let start: usize = report.range.start().into();
        let end: usize = report.range.end().into();
        source.get(start..end).is_some_and(|text| {
            text.starts_with("std::cmp::Ordering::*")
                || text.starts_with("self::Choice::*")
                || text.starts_with("crate::Choice::*")
        })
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

#[test]
fn ignores_an_enum_glob_when_an_explicit_variant_import_shadows_it() {
    let root = SourceFile::parse(
        "enum Choice { First, Second } use self::Choice::*; use Choice::First; fn main() { let _ = First; }",
        Edition::Edition2024,
    )
    .tree();
    assert!(super::collect(root.syntax()).is_empty());
}

#[test]
fn resolves_enum_glob_uses_and_explicit_imports_within_their_module() {
    let source = "enum Choice { First } use Choice::First;
        mod used { use crate::Choice::*; fn f() { let _ = First; } }
        mod unused { use crate::Choice::*; }
        fn main() { let _ = First; }";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let reports = super::collect(parsed.tree().syntax());
    assert_eq!(reports.len(), 1);
    assert_eq!(
        reports
            .first()
            .map(|report| usize::from(report.range.start())),
        source.find("crate::Choice::*")
    );
}
