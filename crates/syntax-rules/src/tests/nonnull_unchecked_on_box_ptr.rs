use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, Provenance};

#[test]
fn requires_the_nested_box_conversion() {
    let source = SourceFile::parse(
        "use std::ptr::NonNull; fn good() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) }; }\
         fn separate(pointer: *mut i32) { let _ = unsafe { NonNull::new_unchecked(pointer) }; }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .count(),
        1
    );
}

#[test]
fn reports_the_unsafe_keyword_for_a_direct_empty_block() {
    let text = "use std::ptr::NonNull; fn f() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) }; }";
    let source = SourceFile::parse(text, Edition::CURRENT);
    let start = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .map(|candidate| usize::from(candidate.range.start()));
    assert_eq!(start, text.find("unsafe"));
}

#[test]
fn box_aliases_do_not_shadow_standard_box_evidence() {
    let source = SourceFile::parse(
        "use std::ptr::NonNull; fn f() { let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box::into_raw(one)) }; { use Box as Box2; let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box2::into_raw(one)) }; } { type Box2<T> = Box<T>; let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box2::into_raw(one)) }; } }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .count(),
        3
    );

    let shadowed = SourceFile::parse(
        "use std::ptr::NonNull; struct Box; impl Box { fn into_raw() {} } fn f() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw()) }; }",
        Edition::CURRENT,
    );
    assert_eq!(
        shadowed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .count(),
        0
    );
}

#[test]
fn unsafe_arguments_keep_the_call_span_and_old_msrv_suppresses_the_lint() {
    let source_text = "use std::ptr::NonNull; unsafe fn make<T>(value: T) -> T { value } fn f() { let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box::into_raw(make(one))) }; } #[clippy::msrv = \"1.98\"] fn old() { let one = Box::new(1); let _ = unsafe { NonNull::new_unchecked(Box::into_raw(one)) }; }";
    let source = SourceFile::parse(source_text, Edition::CURRENT);
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    let span = candidates.first().map(|candidate| {
        source
            .tree()
            .syntax()
            .text()
            .slice(candidate.range)
            .to_string()
    });
    assert_eq!(candidates.len(), 1);
    assert_eq!(
        span.as_deref(),
        Some("NonNull::new_unchecked(Box::into_raw(make(one)))")
    );
}

#[test]
fn requires_both_resolved_standard_functions() {
    let source = SourceFile::parse(
        "use std::ptr::NonNull; fn f() { let _ = unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(1))) }; }",
        Edition::CURRENT,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node));
    assert!(site.is_some());
    if let Some(site) = site {
        let [outer, inner] = site.asks();
        let fact = |ask, path: &str, name: &str| Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Definition(Definition::Method {
                owner: Owner::Inherent {
                    origin: Origin::Builtin,
                    path: path.to_owned(),
                },
                name: name.to_owned(),
            }),
        };
        let good = Facts::from_iter([
            fact(outer, "ptr::non_null::NonNull", "new_unchecked"),
            fact(inner, "boxed::Box", "into_raw"),
        ]);
        assert!(site.check(&good).is_some());
        let wrong_outer = Facts::from_iter([
            fact(outer, "custom::FakeNonNull", "new_unchecked"),
            fact(inner, "boxed::Box", "into_raw"),
        ]);
        assert!(site.check(&wrong_outer).is_none());
        let wrong_inner = Facts::from_iter([
            fact(outer, "ptr::non_null::NonNull", "new_unchecked"),
            fact(inner, "custom::FakeBox", "into_raw"),
        ]);
        assert!(site.check(&wrong_inner).is_none());
    }
}

#[test]
fn macro_site_spans_unsafe_block_and_uses_worker_replacement() -> Result<(), &'static str> {
    use super::MacroSite;
    let text = "macro_rules! identity { ($value:expr) => { $value }; } fn f() { let owned = Box::new(1); let _ = identity!(unsafe { NonNull::new_unchecked(Box::into_raw(owned)) }); }";
    let source = SourceFile::parse(text, Edition::CURRENT);
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| MacroSite::lower(&node));
    let site = site.ok_or("missing site")?;
    assert_eq!(
        source.tree().syntax().text().slice(site.range).to_string(),
        "unsafe { NonNull::new_unchecked(Box::into_raw(owned)) }"
    );
    let facts = Facts::from_iter([Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Listed(Some("Box::into_non_null(owned)".to_owned())),
    }]);
    let (candidate, replacement) = site.check(&facts).ok_or("missing finding")?;
    assert_eq!(replacement, "Box::into_non_null(owned)");
    assert_eq!(candidate.range, site.range);
    Ok(())
}

#[test]
fn macro_site_requires_a_worker_answer() {
    use super::MacroSite;
    let source = SourceFile::parse(
        "macro_rules! identity { ($value:expr) => { $value }; } fn f() { let _ = unsafe { identity!(NonNull::new_unchecked(Box::into_raw(Box::new(1)))) }; }",
        Edition::CURRENT,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| MacroSite::lower(&node));
    assert!(site.is_some());
    if let Some(site) = site {
        assert!(site.check(&Facts::default()).is_none());
    }
}
