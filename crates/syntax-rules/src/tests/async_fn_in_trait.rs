use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn reports_required_and_provided_methods_at_the_async_token() -> Result<(), &'static str> {
    let text = "pub trait Required { async fn call(&self); }\n\
        pub mod api { pub trait Provided { async fn call(&self) {} } }\n\
        pub trait SyncOnly { fn call(&self); }\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let candidates = super::collect(tree.syntax());
    assert_eq!(candidates.len(), 2);
    for candidate in candidates {
        let start = usize::from(candidate.range.start());
        let line_start = text
            .get(..start)
            .and_then(|prefix| prefix.rfind('\n'))
            .map_or(0, |index| index + 1);
        assert_eq!(text.get(start..start + 5), Some("async"));
        assert!(line_start < start);
    }
    Ok(())
}

#[test]
fn excludes_traits_without_explicit_public_reachability() {
    let text = "fn local() { pub trait Local { async fn hidden(&self); } }\n\
        pub(crate) trait Restricted { async fn call(&self); }\n\
        mod private { pub trait Hidden { async fn call(&self); } }\n\
        pub mod api { pub(in crate::api) trait Restricted { async fn call(&self); } }\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    assert!(super::collect(tree.syntax()).is_empty());
}

#[test]
fn excludes_impl_methods_and_free_functions() -> Result<(), &'static str> {
    let text = "pub trait Contract { async fn call(&self); }\n\
        pub struct Service;\n\
        impl Service { pub async fn inherent(&self) {} }\n\
        impl Contract for Service { async fn call(&self) {} }\n\
        pub async fn free() {}\n";
    let tree = SourceFile::parse(text, Edition::Edition2024).tree();
    let candidates = super::collect(tree.syntax());
    assert_eq!(candidates.len(), 1);
    let candidate = candidates
        .first()
        .ok_or("missing trait declaration finding")?;
    let start = usize::from(candidate.range.start());
    assert_eq!(text.get(start..start + 5), Some("async"));
    Ok(())
}
