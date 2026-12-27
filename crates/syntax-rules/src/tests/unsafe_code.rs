use super::check;
use ra_ap_syntax::{AstNode, SourceFile, Edition};

#[test]
fn distinguish_declarations_blocks_and_function_pointers() -> Result<(), Box<dyn std::error::Error>>
{
    let source = r#"
#[inline]
pub unsafe fn f() {}
unsafe trait T {}
unsafe impl T for u32 {}
unsafe extern "C" { unsafe fn g(); }
fn h(){ unsafe { f(); } }
type Callback=unsafe fn();
macro_rules! m { () => {unsafe { f(); }} }
"#;
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let mut sites = Vec::new();
    for finding in parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| check(&node))
    {
        assert_eq!(finding.lint.name, "unsafe_code");
        sites.push(
            source
                .get(std::ops::Range::<usize>::from(finding.range))
                .ok_or("span")?,
        );
    }
    assert_eq!(
        sites,
        [
            "pub unsafe fn f() {}",
            "unsafe trait T {}",
            "unsafe impl T for u32 {}",
            "unsafe extern \"C\" { unsafe fn g(); }",
            "unsafe { f(); }"
        ]
    );
    Ok(())
}
