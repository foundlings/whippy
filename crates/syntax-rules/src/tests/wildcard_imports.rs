use super::{Imports, Site};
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
        .sites
        .iter()
        .flat_map(|site: &Site| {
            let usage_facts = imports
                .module_for(site)
                .into_iter()
                .flat_map(|module| imports.usages(module))
                .map(|(ask, kind)| Fact {
                    ask,
                    provenance: Provenance::Source,
                    answer: Answer::Definition(Definition::Item(match kind {
                        super::ExportKind::Value => Item::Value,
                        super::ExportKind::Module => Item::Other,
                    })),
                });
            std::iter::once(Fact {
                ask: site.resolution,
                provenance: Provenance::Source,
                answer: Answer::Definition(Definition::Item(Item::Other)),
            })
            .chain(usage_facts)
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
        assert_eq!(imports.check(&resolved(&imports)).len(), 1);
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
    assert!(imports.check(&resolved(&imports)).is_empty());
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
    assert_eq!(imports.check(&resolved(&imports)).len(), 1);
}

#[test]
fn excludes_used_prelude_globs() {
    let source = "mod prelude { pub fn value() {} } use crate::prelude::*; fn main() { value(); }";
    let imports = imports(source);
    assert!(imports.check(&resolved(&imports)).is_empty());
}

#[test]
fn excludes_enum_variant_globs() {
    let source = "mod colors { pub enum Color { Red } } use crate::colors::Color::*;";
    let imports = imports(source);
    assert!(imports.check(&resolved(&imports)).is_empty());
}
