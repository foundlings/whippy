use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn finds_unsequenced_reads_in_arithmetic_compound_and_struct_update_siblings() {
    let source = SourceFile::parse(
        "struct Pair { a: i32, b: i32 }\nfn f(mut n: i32, pair: Pair) {\n    let _ = { n = 1; 2 } + n;\n    n += { n = 2; 1 };\n    let _ = Pair { a: n, ..{ n = 3; pair } };\n    let _ = || { let mut x = 0; x += { x = 1; 2 }; };\n    let _ = { n = 1; true } && n > 0;\n    let _ = { n = 0; true } || n == 0;\n    let _ = { let mut n = 1; n = 2; 0 } + n;\n    n = { n = 20; 2 };\n    let _ = (n, || n = 1);\n    let _ = ({ let _ = &n; 1 }, { n = 2; n });\n}",
        Edition::Edition2024,
    );
    let tree = source.tree();
    let sites = tree
        .syntax()
        .descendants()
        .flat_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    let reads = sites
        .iter()
        .map(|site| tree.syntax().text().slice(site.range).to_string())
        .collect::<Vec<_>>();
    assert_eq!(reads.len(), 5);
    assert!(reads.iter().filter(|read| read.as_str() == "n").count() >= 3);
    assert!(reads.iter().any(|read| read == "x"));
    for (index, site) in sites.iter().enumerate() {
        let ask = site.ask();
        assert!(matches!(ask.want, Want::SameLocal(_)));
        let facts = Facts::from_iter([Fact {
            ask,
            answer: if index == sites.len() - 1 {
                Answer::Holds(false)
            } else {
                Answer::Holds(true)
            },
            provenance: Provenance::Source,
        }]);
        let result = site.check(&facts);
        if index == sites.len() - 1 {
            assert!(result.is_none());
        } else {
            assert!(result.is_some());
        }
        if let Some((candidate, message)) = result {
            assert_eq!(candidate.range, site.range);
            assert!(message.starts_with("unsequenced read of `"));
        }
    }
}

#[test]
fn requires_same_local_evidence_and_has_no_suggestion() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "fn f(mut n: i32) { let _ = { n = 1; 2 } + n; }",
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| super::Site::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 1);
    let Some(site) = sites.first() else {
        return Err("expected one candidate site");
    };
    assert!(site.check(&Facts::default()).is_none());
    let ask = site.ask();
    let facts = Facts::from_iter([Fact {
        ask,
        answer: Answer::Holds(false),
        provenance: Provenance::Source,
    }]);
    assert!(site.check(&facts).is_none());
    Ok(())
}
