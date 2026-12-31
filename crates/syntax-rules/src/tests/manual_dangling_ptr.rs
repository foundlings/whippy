use super::{Site, check};
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn checks_literals_against_worker_alignment_and_local_msrv() {
    let source = SourceFile::parse(
        "struct Empty; #[repr(align(8))] struct Aligned(u8); fn f() { let _ = 1 as u8; let _ = 0 as *const u8; let _ = 8 as *const u8; let _ = 1 as *const u8; let _ = 1 as *const _; let _ = 2 as *const u32; let _ = 4 as *mut f32; let _ = 5 as *mut u32; let _ = 0 as *const Empty; let _ = 1 as *const Empty; let _ = 1 as *mut Empty; let _ = 8 as *const Aligned; let _ = 9 as *const Aligned; } #[clippy::msrv = \"1.83\"] fn old() { let _ = 4 as *const u32; } #[clippy::msrv = \"1.84\"] fn new() { let _ = 4 as *mut u32; }",
        Edition::CURRENT,
    );
    let mut checked = Vec::new();
    for cast in source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ra_ap_syntax::ast::CastExpr::cast)
    {
        let Some(site) = Site::lower(cast.syntax()) else {
            continue;
        };
        let alignment = match cast.syntax().text().to_string().as_str() {
            text if text.contains("*const _") => 1,
            text if text.contains("*const u32")
                || text.contains("*mut f32")
                || text.contains("*mut u32") =>
            {
                4
            },
            text if text.contains("*const Empty") => 1,
            text if text.contains("*const Aligned") => 8,
            _ => 1,
        };
        let ask = site.question();
        assert!(site.check(&Facts::default()).is_none());
        let facts = Facts::from_iter([Fact {
            ask,
            provenance: Provenance::Source,
            answer: Answer::Holds(
                matches!(ask.want, Want::PointeeAlignmentAtLeast(value) if value <= alignment),
            ),
        }]);
        checked.push((
            cast.syntax().text().to_string(),
            site.check(&facts).is_some(),
        ));
    }
    assert_eq!(
        checked,
        [
            ("8 as *const u8".to_owned(), false),
            ("1 as *const u8".to_owned(), true),
            ("1 as *const _".to_owned(), true),
            ("2 as *const u32".to_owned(), true),
            ("4 as *mut f32".to_owned(), true),
            ("5 as *mut u32".to_owned(), false),
            ("1 as *const Empty".to_owned(), true),
            ("1 as *mut Empty".to_owned(), true),
            ("8 as *const Aligned".to_owned(), true),
            ("9 as *const Aligned".to_owned(), false),
            ("4 as *mut u32".to_owned(), true),
        ]
    );
}

#[test]
fn accepts_only_standard_matching_alignment_calls() {
    let source = SourceFile::parse(
        "use std::mem; fn f() { let _ = mem::align_of::<u32>() as *const u32; let _ = mem::align_of::<u32>() as *const u8; fn align_of<T>() -> usize { 1 } let _ = align_of::<u16>() as *const u16; }",
        Edition::CURRENT,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| check(&node))
            .count(),
        1
    );
}
