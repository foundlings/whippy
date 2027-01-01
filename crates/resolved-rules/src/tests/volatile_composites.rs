use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

fn sites(source: &str) -> Vec<(String, super::Site)> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    tree.syntax()
        .descendants()
        .filter_map(|node| {
            super::Site::lower(&node)
                .map(|site| (site, tree.syntax().text().slice(site.range).to_string()))
        })
        .map(|(site, written)| (written, site))
        .collect()
}

#[test]
fn lowers_direct_volatile_access_forms() -> Result<(), &'static str> {
    let source = r#"
        fn access(ptr: *mut Registers, value: Registers, raw: std::ptr::NonNull<Registers>) {
            unsafe {
                ptr.write_volatile(value);
                let _ = ptr.read_volatile();
                std::ptr::write_volatile(ptr, value);
                let _ = std::ptr::read_volatile(ptr);
                core::ptr::write_volatile(ptr, value);
                let _ = core::ptr::read_volatile(ptr);
                raw.write_volatile(value);
                let _ = raw.read_volatile();
            }
        }
    "#;
    let found = sites(source);
    assert_eq!(found.len(), 8);
    for (written, site) in found {
        assert!(!written.is_empty());
        assert_eq!(site.question().want, Want::VolatileRecord);
    }
    Ok(())
}

#[test]
fn requires_record_evidence_and_reports_the_type_name() -> Result<(), &'static str> {
    let source = "fn f() { unsafe { ptr.read_volatile() } }";
    let (_, site) = sites(source)
        .into_iter()
        .next()
        .ok_or("expected volatile call")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::VolatileRecord("Registers".to_owned()),
    }]
    .into_iter()
    .collect();
    let (candidate, message) = site.check(&facts).ok_or("expected finding")?;
    assert_eq!(candidate.lint.name, "clippy::volatile_composites");
    assert_eq!(message, "type `Registers` is not volatile-compatible");
    Ok(())
}

#[test]
fn ignores_unrelated_calls_and_method_lookalikes() {
    let source = r#"
        fn read_volatile(_: *const Registers) {}
        struct NonNull;
        impl NonNull { fn read_volatile(&self) {} }
        fn access(ptr: *const Registers) {
            read_volatile(ptr);
            NonNull.read_volatile();
            ptr.other_method();
        }
    "#;
    let candidates = sites(source);
    assert_eq!(candidates.len(), 1);
    for (written, site) in candidates {
        assert_eq!(written, "NonNull.read_volatile()");
        let facts = [Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::Holds(false),
        }]
        .into_iter()
        .collect();
        assert!(site.check(&facts).is_none());
    }
}

#[test]
fn nursery_only() {
    assert_eq!(super::LINT.default, whippy_levels::Level::Allow);
    assert_eq!(super::LINT.groups, &["clippy::nursery"]);
}
