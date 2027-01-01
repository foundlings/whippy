use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{
    Answer, Fact, Facts, IndexRefutableSliceEvidence, IndexRefutableSliceUse, Provenance, Span,
    Want,
};

fn sites(source: &str) -> Vec<Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::IfExpr::cast)
        .flat_map(|branch| Site::lower(&branch))
        .collect()
}

fn facts(site: &Site, uses: Vec<IndexRefutableSliceUse>, needs_ref: bool) -> Facts {
    [Fact {
        ask: site.question(),
        provenance: Provenance::Source,
        answer: Answer::IndexRefutableSlice(Some(IndexRefutableSliceEvidence { needs_ref, uses })),
    }]
    .into_iter()
    .collect()
}

#[test]
fn requires_worker_evidence_and_enforces_the_configured_index_limit() {
    let source = "fn f(value: Option<&[String]>) { if let Some(slice) = value { println!(\"{}\", slice[1]); } }";
    let sites = sites(source);
    let Some(site) = sites.first() else {
        assert_eq!(sites.len(), 1);
        return;
    };
    assert_eq!(site.question().want, Want::IndexRefutableSlice);
    assert!(site.check(&Facts::default(), 2).is_none());
    let inside = facts(
        site,
        vec![IndexRefutableSliceUse {
            index: 1,
            range: Span { start: 0, end: 0 },
        }],
        true,
    );
    assert!(site.check(&inside, 2).is_some());
    let outside = facts(
        site,
        vec![IndexRefutableSliceUse {
            index: 2,
            range: Span { start: 0, end: 0 },
        }],
        true,
    );
    assert!(site.check(&outside, 2).is_none());
    let oversized = facts(
        site,
        vec![IndexRefutableSliceUse {
            index: 4096,
            range: Span { start: 0, end: 0 },
        }],
        false,
    );
    assert!(site.check(&oversized, u64::MAX).is_none());
}

#[test]
fn edits_or_pattern_bindings_and_all_constant_uses_as_one_group() -> Result<(), &'static str> {
    let source = "enum E { A([u8; 3]), B([u8; 3]) } fn f(value: E) { if let E::A(slice) | E::B(slice) = value { println!(\"{} {}\", slice[2], slice[0]); } }";
    let site = sites(source)
        .into_iter()
        .next()
        .ok_or("missing or-pattern binding")?;
    let group = facts(
        &site,
        vec![
            IndexRefutableSliceUse {
                index: 2,
                range: Span { start: 0, end: 0 },
            },
            IndexRefutableSliceUse {
                index: 0,
                range: Span { start: 0, end: 0 },
            },
        ],
        false,
    );
    let (_, edits) = site.check(&group, 3).ok_or("missing edits")?;
    assert_eq!(edits.len(), 4);
    for edit in edits.iter().take(2) {
        assert_eq!(edit.replacement, "[slice_0, _, slice_2, ..]");
    }
    Ok(())
}

#[test]
fn keeps_mutable_and_at_bindings_out_of_the_candidate_set() {
    let found = sites(
        "fn f(value: Option<[u8; 2]>) { if let Some(ref mut slice) = value { slice[0] = 1; } if let Some(slice @ [_, _]) = value { println!(\"{}\", slice[0]); } }",
    );
    assert!(found.is_empty());
}
