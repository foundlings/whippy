use super::Imports;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Definition, Fact, Facts, Item, Provenance};

fn imports(source: &str) -> Imports {
    let mut imports = Imports::default();
    for node in SourceFile::parse(source, Edition::Edition2015)
        .tree()
        .syntax()
        .descendants()
    {
        imports.observe(&node);
    }
    imports
}

fn resolved(imports: &Imports) -> Facts {
    imports
        .asks()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Definition(Definition::Item(Item::Other)),
        })
        .collect()
}

#[test]
fn reports_resolved_private_crate_qualified_inline_module_globs() {
    let source = "mod units { pub fn one() {} } use crate::units::*;";
    let imports = imports(source);
    assert_eq!(imports.check(&resolved(&imports)).len(), 1);
}

#[test]
fn excludes_unresolved_external_public_and_non_module_globs() {
    let source = concat!(
        "mod units; ",
        "pub use crate::units::*; ",
        "use crate::missing::*; ",
        "mod colors { pub enum Color { Red } } use crate::colors::Color::*;",
    );
    let imports = imports(source);
    assert!(imports.check(&resolved(&imports)).is_empty());
}
