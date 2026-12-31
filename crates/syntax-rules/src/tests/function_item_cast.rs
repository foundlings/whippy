use crate::function_item_cast::{LINT, Site};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn collects_only_written_primitive_integer_casts_from_path_operands() {
    let source = SourceFile::parse(
        "fn target() {} fn f(value: u32, pointer: fn()) { let _ = target as usize; let _ = pointer as usize; let _ = value as usize; let _ = target as *const (); let _ = target as _; }",
        Edition::CURRENT,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    assert!(
        sites.iter().all(|site| {
            source.tree().syntax().text().slice(site.range).to_string() == "as usize"
        })
    );
    assert_eq!(LINT.name, "function_casts_as_integer");
}
