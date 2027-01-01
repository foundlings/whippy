use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn lowers_only_public_top_level_collection_parameters() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "use std::collections::{HashMap, HashSet}; pub fn map(_: &HashMap<u8, u8>) {} pub async fn set(_: HashSet<u8>) {} fn private(_: HashSet<u8>) {} impl Example { pub fn method(_: HashSet<u8>) {} }",
        Edition::CURRENT,
    );
    let functions = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .collect::<Vec<_>>();
    let first = functions.first().ok_or("missing map function")?;
    let second = functions.get(1).ok_or("missing set function")?;
    let private = functions.get(2).ok_or("missing private function")?;
    let method = functions.get(3).ok_or("missing method")?;
    assert_eq!(super::Site::lower(first.syntax()).len(), 1);
    assert_eq!(super::Site::lower(second.syntax()).len(), 1);
    assert!(super::Site::lower(private.syntax()).is_empty());
    assert!(super::Site::lower(method.syntax()).is_empty());
    Ok(())
}
