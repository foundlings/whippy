use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn lowers_owned_conversion_borrowed_as_a_direct_argument() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn take(_: &str) {} fn run() { take(&String::from(\"x\").to_string()); }",
        Edition::CURRENT,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing conversion site")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    let (candidate, edit) = site.check(&facts).ok_or("missing candidate")?;
    assert_eq!(candidate.message, "redundant clone");
    let call = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .find(|call| {
            call.name_ref()
                .is_some_and(|name| name.text() == "to_string")
        })
        .ok_or("missing source call")?;
    assert_eq!(candidate.range, edit.range);
    assert_eq!(
        edit.range,
        ra_ap_syntax::TextRange::new(
            call.dot_token().ok_or("missing dot")?.text_range().start(),
            call.syntax().text_range().end(),
        )
    );
    assert!(edit.replacement.is_empty());
    Ok(())
}

#[test]
fn ignores_owned_conversion_not_wrapped_in_a_borrow() {
    let parsed = SourceFile::parse(
        "fn take(_: String) {} fn run() { take(String::from(\"x\").to_string()); }",
        Edition::CURRENT,
    );
    assert!(
        parsed
            .tree()
            .syntax()
            .descendants()
            .all(|node| Site::lower(&node).is_none())
    );
}

#[test]
fn lowers_all_supported_conversion_shapes() {
    let parsed = SourceFile::parse(
        r#"
        use std::ffi::{CString, OsString};
        use std::path::PathBuf;
        fn c(_: &std::ffi::CStr) {}
        fn os(_: &std::ffi::OsStr) {}
        fn path(_: &std::path::Path) {}
        fn text(_: &str) {}
        fn slice(_: &[String]) {}
        fn run() {
            c(&CString::from_vec_with_nul(vec![0]).unwrap().to_owned());
            os(&OsString::from("x").to_os_string());
            path(&PathBuf::from("x").to_path_buf());
            text(&String::from("x").to_string());
            slice(&[String::from("x")].to_owned());
        }
        "#,
        Edition::CURRENT,
    );
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 5);
}
