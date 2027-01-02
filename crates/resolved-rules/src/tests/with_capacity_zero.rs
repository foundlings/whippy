use super::Site;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Origin, Provenance, Type};

fn site(source: &str) -> Option<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
}

fn builtin_facts(site: &Site, path: &str) -> whippy_evidence::Facts {
    let ask = site.question();
    [Fact {
        ask,
        answer: Answer::Type(Type::Adt {
            origin: Origin::Builtin,
            path: path.to_owned(),
            arguments: Vec::new(),
        }),
        provenance: Provenance::Source,
    }]
    .into_iter()
    .collect()
}

#[test]
fn lowers_only_one_direct_literal_zero_argument() {
    assert!(site("fn f() { Vec::with_capacity(0); }").is_some());
    for source in [
        "fn f() { Vec::with_capacity(1); }",
        "fn f(n: usize) { Vec::with_capacity(n); }",
        "fn f() { Vec::with_capacity(0, 1); }",
        "fn f() { custom::with_capacity(0); }",
    ] {
        assert!(site(source).is_none(), "unexpected site in {source}");
    }
}

#[test]
fn requires_a_builtin_target_type_and_produces_new_edit() {
    let found = site("fn f() { std::vec::Vec::<u8>::with_capacity(0); }");
    assert!(found.is_some());
    if let Some(found) = found {
        let facts = builtin_facts(&found, "vec::Vec");
        let result = found.check(&facts);
        assert!(result.is_some());
        if let Some((candidate, edit)) = result {
            assert_eq!(candidate.range, found.range);
            assert_eq!(edit.range, found.range);
            assert_eq!(edit.replacement, "std::vec::Vec::<u8>::new()");
        }
        assert!(found.check(&builtin_facts(&found, "my_crate::Vec")).is_none());
    }
}

#[test]
fn excludes_comment_bearing_edits() {
    let found = site("fn f() { Vec::with_capacity(/* keep */ 0); }");
    assert!(found.is_some());
    if let Some(found) = found {
        assert!(found.check(&builtin_facts(&found, "vec::Vec")).is_none());
    }
}

