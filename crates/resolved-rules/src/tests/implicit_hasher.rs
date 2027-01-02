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

#[test]
fn lowers_collection_targets_in_trait_impl_self_types() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "use std::collections::{HashMap, HashSet}; pub trait Store<T> {} impl<K, V> Store<u8> for HashMap<K, V> {} impl Store<u16> for (HashMap<u8, u32>,) {} impl Store<u32> for HashSet<String> {} impl Store<u64> for HashMap<u8, u32, std::collections::hash_map::RandomState> {} struct Custom; impl Store<u8> for Custom {} impl<K, V> HashMap<K, V> {}",
        Edition::CURRENT,
    );
    let implementations = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Impl::cast)
        .collect::<Vec<_>>();
    let first = implementations
        .first()
        .ok_or("missing generic implementation")?;
    let tuple = implementations
        .get(1)
        .ok_or("missing tuple implementation")?;
    let set = implementations.get(2).ok_or("missing set implementation")?;
    let explicit = implementations
        .get(3)
        .ok_or("missing explicit implementation")?;
    let custom = implementations
        .get(4)
        .ok_or("missing custom implementation")?;
    let inherent = implementations
        .get(5)
        .ok_or("missing inherent implementation")?;

    let generic_sites = super::Site::lower(first.syntax());
    assert_eq!(generic_sites.len(), 1);
    assert_eq!(
        generic_sites
            .first()
            .ok_or("missing generic site")?
            .type_text,
        "K, V"
    );
    assert_eq!(
        generic_sites
            .first()
            .ok_or("missing generic site")?
            .generic_text,
        "<K, V>"
    );
    let tuple_sites = super::Site::lower(tuple.syntax());
    assert_eq!(tuple_sites.len(), 1);
    assert_eq!(
        tuple_sites.first().ok_or("missing tuple site")?.type_text,
        "u8, u32"
    );
    assert!(
        tuple_sites
            .first()
            .ok_or("missing tuple site")?
            .generic_text
            .is_empty()
    );
    assert_eq!(super::Site::lower(set.syntax()).len(), 1);
    assert!(super::Site::lower(explicit.syntax()).is_empty());
    assert!(super::Site::lower(custom.syntax()).is_empty());
    assert!(super::Site::lower(inherent.syntax()).is_empty());
    Ok(())
}
