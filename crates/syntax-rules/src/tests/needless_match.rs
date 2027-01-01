use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn reconstructed_values_wait_for_matching_types() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f() {
        let _ = match x { Some(n) => Some(n), None => None };
        let _ = if let Some(n) = x { Some(n) } else { None };
        let _ = match x { Some(ref n) => Some(n), None => None };
        let _ = match x { Some(n) => Some(n + 1), None => None };
        let _ = match x { Some(n) => { touch(); Some(n) }, None => None };
    }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Rebuilt::lower(&node))
        .collect();
    let [matching, if_let] = sites.as_slice() else {
        return Err("expected two reconstructed values");
    };
    assert!(matching.check(&Facts::default()).is_none());
    assert!(if_let.check(&Facts::default()).is_none());
    assert_eq!(matching.question().want, Want::IdentityMatch);
    let facts = [Fact {
        ask: matching.question(),
        answer: Answer::Holds(true),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect();
    assert!(matching.check(&facts).is_some());
    Ok(())
}

#[test]
fn supports_path_guards_generic_constructors_and_at_bindings() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f(t: Result<i32, &'static str>, flag: bool) {
            let _ = match t { Ok(v) => Ok::<_, &'static str>(v), err @ Err(_) => err };
            let _ = match t { _ if flag => t, _ => t };
            let _ = match t { _ if side_effect() => t, _ => t };
            let _ = match t { Ok(v) => Ok::<_, &'static str>(v), err @ Err(_) => return };
        }
        fn side_effect() -> bool { true }",
        Edition::Edition2024,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Rebuilt::lower(&node))
        .collect();
    let [generic, guarded] = sites.as_slice() else {
        return Err("expected generic at-binding and pure-guard matches");
    };
    assert_eq!(generic.replacement.as_deref(), Some("t"));
    assert_eq!(guarded.replacement.as_deref(), Some("t"));
    Ok(())
}
