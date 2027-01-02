use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_only_direct_clone_assignments_outside_clone_impls_and_tests() {
    let source = SourceFile::parse(
        r#"
        struct Value;
        impl Clone for Value {
            fn clone(&self) -> Self { Self }
            fn clone_from(&mut self, source: &Self) { *self = source.clone(); }
        }
        fn accepted(mut value: Value, source: &Value) {
            value = source.clone();
        }
        #[test]
        fn skipped_test() {
            let mut value = Value;
            let source = Value;
            value = source.clone();
        }
        "#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    assert_eq!(
        sites.first().map(|site| site.question().want),
        Some(Want::AssigningClone)
    );
}

#[test]
fn emits_only_when_typed_worker_evidence_holds() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "fn assign(mut value: Value, source: &Value) { value = source.clone(); }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))
        .ok_or("missing clone assignment")?;
    let fact = |holds| Fact {
        ask: site.question(),
        answer: Answer::Holds(holds),
        provenance: Provenance::Source,
    };
    assert!(site.check(&Facts::from_iter([fact(true)])).is_some());
    assert!(site.check(&Facts::from_iter([fact(false)])).is_none());
    Ok(())
}

#[test]
fn lowers_boxed_clone_assignments_separately() {
    let source = SourceFile::parse(
        r#"
        fn assign(mut dst: Box<Value>, src: Value) {
            *dst = src.clone();
            *dst = Clone::clone(&src);
        }
        "#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::BoxedSite::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 2);
    assert!(
        sites
            .iter()
            .all(|site| site.question().want == Want::BoxedClone)
    );
}

#[test]
fn boxed_candidate_requires_worker_evidence() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "fn assign(mut dst: Box<Value>, src: Value) { *dst = src.clone(); }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::BoxedSite::lower(&node))
        .ok_or("missing boxed clone assignment")?;
    let fact = |holds| Fact {
        ask: site.question(),
        answer: Answer::Holds(holds),
        provenance: Provenance::Source,
    };
    let (_, edit) = site
        .check(&Facts::from_iter([fact(true)]))
        .ok_or("missing boxed clone candidate")?;
    assert_eq!(edit.replacement, "(*dst).clone_from(&src)");
    assert!(site.check(&Facts::from_iter([fact(false)])).is_none());
    Ok(())
}

#[test]
fn lowers_standard_format_clone_forms_with_pinned_edits() {
    let source = SourceFile::parse(
        r#"
        fn assign(mut dst: String) {
            dst = format!("value").clone();
            dst = Clone::clone(&format!("value"));
            dst = format!("value").to_owned();
            dst = ToOwned::to_owned(&format!("value"));
            dst = format!("value");
        }
        "#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::FormatSite::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 4);
    let edits = sites
        .iter()
        .filter_map(|site| {
            site.check(&Facts::from_iter([Fact {
                ask: site.question(),
                answer: Answer::Holds(true),
                provenance: Provenance::Source,
            }]))
        })
        .map(|(_, edit)| edit.replacement)
        .collect::<Vec<_>>();
    assert_eq!(
        edits,
        [
            "dst.clone_from(&format!(\"value\"))",
            "Clone::clone_from(&mut dst, &format!(\"value\"))",
            "format!(\"value\").clone_into(&mut dst)",
            "ToOwned::clone_into(&format!(\"value\"), &mut dst)",
        ]
    );
}

#[test]
fn skips_format_clones_in_test_and_clone_implementations() {
    let source = SourceFile::parse(
        r#"
        struct Value(String);
        impl Clone for Value {
            fn clone(&self) -> Self {
                let mut dst = String::new();
                dst = format!("value").clone();
                self.0.clone();
                Self(dst)
            }
        }
        #[test]
        fn skipped() {
            let mut dst = String::new();
            dst = format!("value").clone();
        }
        "#,
        Edition::Edition2024,
    );
    assert!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| super::FormatSite::lower(&node))
            .next()
            .is_none()
    );
}
