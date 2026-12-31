#![allow(clippy::expect_used, reason = "test setup must fail clearly if its written site is absent")]

use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Constant, Definition, Fact, Facts, Owner, Provenance, Want};

#[test]
fn recognizes_exact_chunk_methods_on_written_slice_parameters() {
    let parsed = SourceFile::parse(
        "fn f(slice: &[u8], other: Vec<u8>) { let _ = slice.chunks_exact(2); let _ = other.chunks_exact(2); let n = 2; let _ = slice.chunks_exact(n); } fn g(slice: &mut [u8]) { let _ = slice.chunks_exact_mut(2); }",
        Edition::Edition2024,
    );
    assert!(parsed.errors().is_empty());
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node))
        .collect();
    assert_eq!(sites.len(), 4);
}

#[test]
fn accepts_const_evaluable_arguments_without_changing_direct_constant_meanings() {
    let parsed = SourceFile::parse(
        "fn f(slice: &[u8]) { let _ = slice.chunks_exact(value); }",
        Edition::Edition2024,
    );
    let site = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(super::Site::lower)
        .expect("written slice method lowers");
    let facts = [site.ask(), site.const_evaluatable_ask(), site.definition_ask()]
        .into_iter()
        .map(|ask| Fact {
            answer: match ask.want {
                Want::DirectConstant => Answer::Constant(Constant::Runtime),
                Want::ConstEvaluatable => Answer::Holds(true),
                Want::Definition => Answer::Definition(Definition::Method {
                    owner: Owner::NonAdt,
                    name: "chunks_exact".to_owned(),
                }),
                _ => Answer::Constant(Constant::Unknown),
            },
            ask,
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    assert!(site.check(&facts).is_some());

    let facts = [site.ask(), site.const_evaluatable_ask(), site.definition_ask()]
        .into_iter()
        .map(|ask| Fact {
            answer: match ask.want {
                Want::DirectConstant => Answer::Constant(Constant::Integer(0)),
                Want::ConstEvaluatable => Answer::Holds(true),
                Want::Definition => Answer::Definition(Definition::Method {
                    owner: Owner::NonAdt,
                    name: "chunks_exact".to_owned(),
                }),
                _ => Answer::Constant(Constant::Unknown),
            },
            ask,
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    assert!(site.check(&facts).is_none());
}
