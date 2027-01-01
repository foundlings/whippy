use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange, TextSize};

#[test]
fn collects_written_pointer_targets_and_rejects_method_forms() {
    let source = SourceFile::parse(
        "fn f(pointer: *const u32, mutable: *mut u32) { let _ = pointer as *mut u32; let _ = mutable as *const u32; let _ = pointer as *const u32; let _ = pointer as *mut i32; let _ = pointer as _; let _ = pointer as *mut _; let _ = mutable.cast_const(); let _ = std::ptr::null::<u32>() as *mut u32; let _ = std::ptr::null_mut::<u32>() as *const u32; let _ = std::ptr::null::<u32>().cast_mut(); let _ = std::ptr::null_mut::<u32>().cast_const(); let _ = std::ptr::null::<u32>() as *mut i32; let _ = std::ptr::null::<u32>().cast_mut(); }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    // Syntax collects the changed pointee too. Only resolution can rule out aliases.
    let text = source.tree().syntax().to_string();
    let written = sites
        .iter()
        .map(|site| text.get(std::ops::Range::<usize>::from(site.range)))
        .collect::<Vec<_>>();
    assert_eq!(
        written,
        [
            Some("pointer as *mut u32"),
            Some("mutable as *const u32"),
            Some("pointer as *const u32"),
            Some("pointer as *mut i32"),
            Some("std::ptr::null::<u32>() as *mut u32"),
            Some("std::ptr::null_mut::<u32>() as *const u32"),
            Some("std::ptr::null::<u32>() as *mut i32"),
        ]
    );
}

#[test]
fn records_the_msrv_boundary_and_exact_cast_span() -> Result<(), &'static str> {
    let text = "#[clippy::msrv = \"1.64\"] fn old(pointer: *const u32) { let _ = pointer as *mut u32; } #[clippy::msrv = \"1.65\"] fn new(pointer: *const u32) { let _ = pointer as *mut u32; }";
    let source = SourceFile::parse(text, Edition::Edition2024);
    let mut sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>()
        .into_iter();
    let old = sites.next().ok_or("missing old-MSRV cast")?;
    let new = sites.next().ok_or("missing new-MSRV cast")?;
    assert!(sites.next().is_none());
    assert!(!old.available(None, None));
    assert!(new.available(None, None));
    let span = new.question().span;
    let range = TextRange::new(TextSize::new(span.start), TextSize::new(span.end));
    let range: std::ops::Range<usize> = range.into();
    assert_eq!(text.get(range), Some("pointer as *mut u32"));
    Ok(())
}

#[test]
fn null_constness_method_shapes_are_lowered_for_worker_resolution() {
    let source = SourceFile::parse(
        "fn f() { let _ = std::ptr::null::<u32>().cast_mut(); let _ = std::ptr::null_mut::<u32>().cast_const(); let _ = custom::null::<u32>().cast_mut(); let _ = std::ptr::null::<u32>().cast_mut::<i32>(); } mod custom { pub fn null<T>() -> *const T { std::ptr::null() } }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::lower_null_method(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
}
