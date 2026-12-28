use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn observes_group_leaves_and_qualified_references_before_reporting() {
    let file = SourceFile::parse(
        concat!(
            "use {std, core};",
            "mod parent { use std; mod guarded { use std; fn f() { let _: self::std::fmt::Error; } } }",
            "mod other { use std; use ::core; }",
            "mod aliases { use std as standard; pub use core; fn f() { use std; } }",
            "mod grouped { use {core, std}; use self::{core::fmt as printing}; }",
            "mod restricted { pub(crate) use std; }",
            "mod direct { use core; use self::core::{fmt}; }",
        ),
        Edition::Edition2024,
    );
    assert!(file.errors().is_empty());
    let tree = file.tree();
    let mut imports = super::Imports::default();
    for node in tree.syntax().descendants() {
        imports.observe(&node);
    }
    let spans: Vec<_> = imports
        .finish()
        .map(|candidate| tree.syntax().text().slice(candidate.range).to_string())
        .collect();
    assert_eq!(
        spans,
        ["core", "use std;", "core", "std", "pub(crate) use std;"]
    );
}
