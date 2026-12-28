use super::check;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn written_repr_lists() -> Result<(), Box<dyn std::error::Error>> {
    let source = "
        #[repr(packed)] struct Implicit(u8);
        #[repr(packed(2))] union Sized { field: u32 }
        #[repr(C, packed)] struct Explicit(u8);
        #[repr(Rust)] #[repr(packed)] struct Qualified(u8);
        #[repr(packed)] #[cfg_attr(any(), repr(C))] struct Conditional(u8);
        #[custom::repr(packed)] struct Lookalike(u8);
    ";
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let sites = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
        .map(|site| {
            source
                .get(std::ops::Range::<usize>::from(site.range))
                .ok_or("span")
        })
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(
        sites,
        ["struct Implicit(u8);", "union Sized { field: u32 }"]
    );
    Ok(())
}
