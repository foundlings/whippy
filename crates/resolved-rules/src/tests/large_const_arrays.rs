use super::Constant;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_a_proven_layout_and_checks_only_owned_const_arrays() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "const DATA: ([u32; 8], & [u32; 1]) = ([0; 8], & [0; 1]);
        static STATIC: [u32; 8] = [0; 8];
        struct Record;
        impl Record { const DATA: [u32; 8] = [0; 8]; }",
        Edition::CURRENT,
    );
    assert!(parsed.errors().is_empty());
    let tree = parsed.tree();
    let mut constants = tree
        .syntax()
        .descendants()
        .filter_map(|node| Constant::lower(&node));
    let constant = constants.next().ok_or("missing array")?;
    assert!(constants.next().is_none());
    assert!(constant.check(&Facts::default(), 31).is_none());
    let facts = |limit, known_layout| {
        constant
            .questions(limit)
            .zip([Answer::Holds(false), Answer::Holds(known_layout)])
            .map(|(ask, answer)| Fact {
                ask,
                answer,
                provenance: Provenance::Source,
            })
            .collect()
    };
    assert!(constant.check(&facts(31, false), 31).is_none());
    assert!(constant.check(&facts(31, true), 31).is_some());
    assert!(constant.check(&facts(31, true), 32).is_none());
    Ok(())
}
