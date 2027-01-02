use super::Imports;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

fn imports(source: &str) -> Imports {
    let mut imports = Imports::default();
    let file = SourceFile::parse(source, Edition::Edition2015).tree();
    for node in file.syntax().descendants() {
        imports.observe(&node);
    }
    imports.finish(file.syntax());
    imports
}

fn resolved(imports: &Imports) -> Facts {
    imports
        .asks()
        .map(|(_, ask)| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        })
        .collect()
}

#[test]
fn reports_used_private_inline_module_globs_in_both_path_forms() {
    for source in [
        "mod units { pub fn one() {} } use crate::units::*; fn main() { one(); }",
        "mod units { pub fn one() {} } use units::*; fn main() { one(); }",
        "mod units { pub mod inner_mod { pub fn foo() {} } } use crate::units::*; fn main() { inner_mod::foo(); }",
    ] {
        let imports = imports(source);
        assert_eq!(imports.check(&resolved(&imports), |_| true).len(), 1);
    }
}

#[test]
fn excludes_unused_globs_and_unresolved_or_public_imports() {
    let source = concat!(
        "mod units { pub fn one() {} } use crate::units::*; ",
        "mod external; ",
        "pub use crate::units::*; ",
        "use crate::missing::*; ",
    );
    let imports = imports(source);
    assert!(imports.check(&resolved(&imports), |_| true).is_empty());
}

#[test]
fn unrelated_module_qualifiers_do_not_mark_the_glob_as_used() {
    let source = concat!(
        "mod units { pub mod inner_mod { pub fn foo() {} } } ",
        "mod other { pub mod unrelated { pub fn bar() {} } } ",
        "use crate::units::*; use crate::other::*; ",
        "fn main() { unrelated::bar(); }",
    );
    let imports = imports(source);
    assert_eq!(imports.check(&resolved(&imports), |_| true).len(), 1);
}

#[test]
fn excludes_used_prelude_globs() {
    let source = "mod prelude { pub fn value() {} } use crate::prelude::*; fn main() { value(); }";
    let imports = imports(source);
    assert!(imports.check(&resolved(&imports), |_| true).is_empty());
}

#[test]
fn excludes_enum_variant_globs() {
    let source = "mod colors { pub enum Color { Red } } use crate::colors::Color::*;";
    let imports = imports(source);
    assert!(imports.check(&resolved(&imports), |_| true).is_empty());
}

#[test]
fn ancestor_globs_request_scoped_member_evidence_and_replace_the_full_path() {
    for (source, replacement) in [
        (
            "mod parent { fn one() {} mod child { use super::*; fn call() { one(); } } }",
            "super::one",
        ),
        (
            "mod parent { fn one() {} mod child { mod grand { use super::super::*; fn call() { one(); } } } }",
            "super::super::one",
        ),
        (
            "mod parent { fn one() {} mod child { use crate::parent::*; fn call() { one(); } } }",
            "crate::parent::one",
        ),
        (
            "mod super_imports { fn one() {} mod child { use super::super::super_imports::*; fn call() { one(); } } }",
            "super::super::super_imports::one",
        ),
    ] {
        let imports = imports(source);
        let facts = resolved(&imports);
        let edits = imports.ancestor_edits(&facts);
        assert_eq!(edits.len(), 1, "{source}");
        assert_eq!(edits.first().map(|edit| edit.1), Some(replacement));
    }
}

#[test]
fn ancestor_globs_ignore_unused_other_scope_and_test_only_uses() {
    let source = concat!(
        "mod parent { fn one() {} mod child { use super::*; fn call() { one(); } ",
        "mod nested { fn unrelated() { one(); } } } }",
        "#[cfg(test)] mod tests { use crate::parent::*; fn call() { one(); } }",
        "mod unused { use crate::parent::*; fn call() {} }",
        "mod shadow { use crate::parent::*; fn one() {} fn call() { one(); } }",
    );
    let imports = imports(source);
    let edits = imports.ancestor_edits(&resolved(&imports));
    assert_eq!(edits.len(), 1, "{source}");
    assert_eq!(edits.first().map(|edit| edit.1), Some("super::one"));
}

#[test]
fn never_drop_another_imported_item_from_a_single_name_edit() {
    let source =
        "mod a { fn f() {} struct S; mod b { use super::*; fn run() { f(); let _ = S; } } }";
    let imports = imports(source);
    assert!(imports.ancestor_edits(&resolved(&imports)).is_empty());
}

#[test]
fn reports_only_used_function_local_glob_leaves() {
    let source = concat!(
        "mod space { ",
        "mod alpha { pub fn first() {} } ",
        "mod beta { pub fn second() {} } ",
        "mod spare { pub fn third() {} } ",
        "fn both() { use self::{alpha::*, beta::*, spare::*}; first(); second(); } ",
        "}"
    );
    let imports = imports(source);
    let candidates = imports.check(&resolved(&imports), |_| true);
    assert_eq!(candidates.len(), 2);
}

#[test]
fn reports_spaced_crate_qualified_local_glob_leaf() {
    let source = concat!(
        "mod units { pub fn work() {} } ",
        "fn main() { use crate:: units:: *; work(); }"
    );
    let imports = imports(source);
    assert_eq!(imports.check(&resolved(&imports), |_| true).len(), 1);
}

#[test]
fn leaves_ambiguous_function_local_glob_members_unreported() {
    let source = concat!(
        "mod space { ",
        "mod alpha { pub fn same() {} } ",
        "mod beta { pub fn same() {} } ",
        "fn run() { use self::{alpha::*, beta::*}; same(); } }"
    );
    let imports = imports(source);
    assert!(imports.check(&resolved(&imports), |_| true).is_empty());
}

#[test]
fn reexport_edits_require_all_referenced_members() {
    let group = imports(
        "mod api { pub use self::inner::*; mod inner { pub fn run() {} pub struct Tag; } } fn test() { use crate::api::*; run(); let _ = Tag; run(); }",
    );
    let facts = resolved(&group);
    let sites = group.check(&facts, |_| true);
    assert_eq!(sites.len(), 1);
    assert_eq!(
        sites.first().and_then(|s| group.local_edit(s.range)),
        Some("crate::api::{run, Tag}")
    );
    let partial = group
        .asks()
        .take(1)
        .map(|(_, ask)| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        })
        .collect();
    assert!(group.check(&partial, |_| true).is_empty());
}
