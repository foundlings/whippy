use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    let mut sites = Vec::new();
    for node in parsed.tree().syntax().descendants() {
        if let Some(function) = ast::Fn::cast(node.clone()) {
            sites.extend(Site::function(&function));
        }
        if let Some(closure) = ast::ClosureExpr::cast(node) {
            sites.extend(Site::closure(&closure));
        }
    }
    sites
}

#[test]
fn finds_branch_closure_and_await_tail_leaves() {
    let found = sites(
        "fn value(flag: bool) -> u8 { if flag { 1 } else { 2 } }\
         fn closure() { let _ = || { 3 }; }\
         async fn async_closure() { let _ = async || work().await; }",
    );
    assert_eq!(found.len(), 4);
}

#[test]
fn finds_only_breaks_targeting_the_tail_loop() {
    let found = sites(
        "fn value(flag: bool) -> u8 { 'outer: loop { let _inner = loop { break 0; }; if flag { break 'outer 1; } else { break 2; } } } fn shadowed() { 'same: loop { 'same: { break 'same 3; } } } fn async_boundary() { loop { let _future = async { loop { break 4; } }; } }",
    );
    assert_eq!(found.len(), 2);
}

#[test]
fn ignores_breaks_inside_closure_bodies() {
    let parsed = SourceFile::parse(
        "fn value() -> u8 { loop { let _ = || loop { break 0; }; break 1; } }",
        Edition::Edition2024,
    );
    let function = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::Fn::cast);
    let found = function.as_ref().map_or_else(Vec::new, Site::function);
    assert_eq!(found.len(), 1);
}

#[test]
fn needs_resolved_non_unit_non_never_evidence() -> Result<(), &'static str> {
    let site = sites("fn value() -> u8 { 1 }")
        .into_iter()
        .next()
        .ok_or("missing site")?;
    assert!(site.check(&Facts::default()).is_none());
    assert!(site.unresolved(&Facts::default()));

    let resolved = site
        .asks()
        .into_iter()
        .zip([
            Answer::Holds(false),
            Answer::Type(Type::Integer("u8".into())),
        ])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(site.check(&resolved).is_some());
    assert!(!site.unresolved(&resolved));

    let unit = site
        .asks()
        .into_iter()
        .zip([
            Answer::Holds(true),
            Answer::Type(Type::Integer("u8".into())),
        ])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(site.check(&unit).is_none());

    let never = site
        .asks()
        .into_iter()
        .zip([Answer::Holds(false), Answer::Type(Type::Never)])
        .map(|(ask, answer)| Fact {
            ask,
            provenance: Provenance::Source,
            answer,
        })
        .collect();
    assert!(site.check(&never).is_none());
    Ok(())
}
