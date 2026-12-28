use crate::cast_lossless::Cast;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn needs(code: &str) -> Option<(bool, bool)> {
    let tree = SourceFile::parse(code, Edition::Edition2024).tree();
    let cast = tree
        .syntax()
        .descendants()
        .find_map(|node| Cast::lower(&node))?;
    Some((cast.may_be_same_primitive(), cast.may_be_slice()))
}

#[test]
fn skips_only_proven_non_pointer_widening() {
    assert_eq!(needs("fn f(v:u8)->u16 { v as u16 }"), Some((false, false)));
    assert_eq!(needs("fn f(v:u16)->u16 { v as u16 }"), Some((true, false)));
    assert_eq!(
        needs("fn f(mut v:u8)->u16 { v = 0; v as u16 }"),
        Some((true, false))
    );
    for code in [
        "type u16=u8; fn f(v:u8)->u16 { v as u16 }",
        "type r#u16=u8; fn f(v:u8)->u16 { v as u16 }",
        "use alias::N as u16; fn f(v:u8)->u16 { v as u16 }",
        "use alias::*; fn f(v:u8)->u16 { v as u16 }",
        "fn f(v:u8)->u16 { type u16=u8; v as u16 }",
        "fn f<u16>(v:u8)->u16 { v as u16 }",
    ] {
        assert_eq!(needs(code), Some((true, true)), "{code}");
    }
}
